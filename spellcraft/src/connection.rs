//! Per-connection state machine: Handshake -> Status | Login.

use crate::config::Config;
use crate::roster::Roster;
use incantation::{read_packet, write_packet, Packet, Reader, Writer};
use serde_json::json;
use std::io;
use std::sync::Arc;
use summoner::Mode;
use incantation::{Link, Threshold};
use tokio::io::BufReader;
use tokio::net::{tcp::{OwnedReadHalf, OwnedWriteHalf}, TcpStream};

struct Connection {
    reader: Link<BufReader<OwnedReadHalf>>,
    writer: Link<OwnedWriteHalf>,
}

impl Connection {
    fn new(stream: TcpStream) -> Self {
        let (r, w) = stream.into_split();
        // Both halves share one compression threshold, so they switch together.
        let threshold = Threshold::new();
        Self {
            reader: Link::new(BufReader::new(r), threshold.clone()),
            writer: Link::new(w, threshold),
        }
    }

    async fn recv(&mut self) -> io::Result<Packet> {
        read_packet(&mut self.reader).await
    }

    async fn send(&mut self, id: i32, data: &[u8]) -> io::Result<()> {
        write_packet(&mut self.writer, id, data).await
    }
}

pub async fn handle(stream: TcpStream, cfg: Arc<Config>, roster: Arc<Roster>) -> io::Result<()> {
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
        2 => {
            let Connection { mut reader, mut writer } = conn;
            let player = summoner::login(&mut reader, &mut writer, protocol_version, Mode::Offline).await?;
            if let Some(player) = player {
                if protocol_version == spellbook::NATIVE {
                    let mut skin_parts = crate::roster::DEFAULT_SKIN_PARTS;
                    if crate::configuration::run(&mut reader, &mut writer, &mut skin_parts).await? {
                        crate::play::run(reader, &mut writer, &player.name, player.uuid, skin_parts, player.textures, &cfg, &roster).await?;
                    } else {
                        incantation::log_line!("[spellcraft] {} refused: missing core pack", player.name);
                    }
                } else {
                    incantation::log_line!("[spellcraft] {} configuration for protocol {protocol_version} is not translated yet", player.name);
                }
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

async fn status(conn: &mut Connection, client_protocol: i32, cfg: &Config) -> io::Result<()> {
    // Status Request (0x00), empty payload.
    conn.recv().await?;

    // Joinable clients get their own protocol number, so the server list shows
    // them as compatible. Other versions get the native number and show as
    // incompatible, because they can't join yet.
    let name = "Spellcraft";
    let protocol = spellbook::advertised_protocol(client_protocol);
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
