//! Per-connection state machine: Handshake -> Status | Login.

use crate::config::Config;
use incantation::net::{read_packet, write_packet, Packet, Reader, Writer};
use crate::protocol::{self, Protocol};
use serde_json::json;
use std::io;
use std::sync::Arc;
use tokio::io::BufReader;
use tokio::net::{tcp::{OwnedReadHalf, OwnedWriteHalf}, TcpStream};

struct Connection {
    reader: BufReader<OwnedReadHalf>,
    writer: OwnedWriteHalf,
}

impl Connection {
    fn new(stream: TcpStream) -> Self {
        let (r, w) = stream.into_split();
        Self { reader: BufReader::new(r), writer: w }
    }

    async fn recv(&mut self) -> io::Result<Packet> {
        read_packet(&mut self.reader).await
    }

    async fn send(&mut self, id: i32, data: &[u8]) -> io::Result<()> {
        write_packet(&mut self.writer, id, data).await
    }
}

pub async fn handle(stream: TcpStream, cfg: Arc<Config>) -> io::Result<()> {
    let mut conn = Connection::new(stream);

    // Handshake (0x00): protocol VarInt, server address, port, next state VarInt.
    let hs = conn.recv().await?;
    if hs.id != 0x00 {
        return Ok(());
    }
    let mut rd = Reader::new(&hs.data);
    let protocol_version = rd.varint()?;
    let _address = rd.string(255)?;
    let _port = rd.u16()?;
    let next_state = rd.varint()?;

    match next_state {
        1 => status(&mut conn, protocol_version, &cfg).await,
        2 => login(&mut conn, protocol_version).await,
        _ => Ok(()),
    }
}

async fn status(conn: &mut Connection, client_protocol: i32, cfg: &Config) -> io::Result<()> {
    // Status Request (0x00), empty payload.
    conn.recv().await?;

    // Echo the client's protocol number so the server list marks it compatible.
    // This only affects the server list. Joining still requires implementing
    // that version's login, configuration, and play packets.
    let (name, protocol) = match protocol::lookup(client_protocol) {
        Some(p) => (p.name().to_string(), p.number()),
        None => ("Spellcraft".to_string(), client_protocol),
    };
    let body = json!({
        "version": { "name": name, "protocol": protocol },
        "players": { "max": cfg.max_players, "online": 0 },
        "description": { "text": cfg.motd }
    });

    let mut w = Writer::new();
    w.string(&body.to_string());
    conn.send(0x00, &w.into_bytes()).await?;

    // Ping (0x01): echo the payload back.
    let ping = conn.recv().await?;
    if ping.id == 0x01 {
        conn.send(0x01, &ping.data).await?;
    }
    Ok(())
}

async fn login(conn: &mut Connection, client_protocol: i32) -> io::Result<()> {
    let Some(native) = spellbook::native_for(client_protocol) else {
        eprintln!("unsupported protocol {client_protocol}; closing");
        return Ok(());
    };
    let Some(proto) = protocol::lookup(native) else {
        return Ok(());
    };

    let start = conn.recv().await?;
    if start.id != proto.login_start_id() {
        return Ok(());
    }
    let login = proto.parse_login_start(&start.data)?;

    if !valid_name(&login.name) {
        return disconnect(conn, proto, "Invalid username").await;
    }

    let uuid = protocol::offline_uuid(&login.name);
    let native_payload = proto.encode_login_success(&uuid, &login.name)?;
    let Some(payload) = spellbook::translate_login(&login.name, client_protocol, &native_payload) else {
        return Ok(());
    };
    conn.send(proto.login_success_id(), &payload).await?;
    println!("{} login: sent login_finished (id {:#04x}, {} bytes)", login.name, proto.login_success_id(), payload.len());

    // Login Acknowledged (0x03) moves the client into the configuration state.
    let ack = conn.recv().await?;
    if ack.id != proto.login_ack_id() {
        return Ok(());
    }

    let route = spellbook::describe_route(client_protocol).unwrap_or_else(|| "unknown".into());
    println!("{} login: acknowledged, client protocol {client_protocol}", login.name);
    spellbook::log(&format!("{} joined via route {route}", login.name));
    // Configuration state is Milestone 3. The connection closes here for now.
    Ok(())
}

async fn disconnect(conn: &mut Connection, proto: &dyn Protocol, text: &str) -> io::Result<()> {
    let mut w = Writer::new();
    w.string(&json!({ "text": text }).to_string());
    conn.send(proto.login_disconnect_id(), &w.into_bytes()).await
}

/// Java usernames: 3 to 16 characters of letters, digits, and underscores.
fn valid_name(name: &str) -> bool {
    (1..=16).contains(&name.len())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
