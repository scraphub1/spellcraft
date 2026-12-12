//! summoner: player logins.
//!
//! Offline mode is implemented. Online mode (Mojang authentication) and skins
//! will be added here.

pub mod protocol;

use incantation::{read_packet, write_packet, Writer};
use protocol::{offline_uuid, Uuid};
use serde_json::json;
use std::io;
use tokio::io::{AsyncRead, AsyncWrite};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Offline,
    Online,
}

pub struct Player {
    pub name: String,
    pub uuid: Uuid,
    pub mode: Mode,
}

/// Runs the login exchange: Login Start, Login Success, Login Acknowledged.
/// Returns the player on success, or `None` if the login was refused or the
/// client left. Errors are I/O or malformed packets.
pub async fn login<R, W>(r: &mut R, w: &mut W, client_protocol: i32, mode: Mode) -> io::Result<Option<Player>>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    if mode == Mode::Online {
        return Err(io::Error::new(io::ErrorKind::Unsupported, "online mode is not implemented yet"));
    }

    let Some(native) = spellbook::native_for(client_protocol) else {
        log(&format!("unsupported protocol {client_protocol}, login refused"));
        return Ok(None);
    };
    let Some(proto) = protocol::lookup(native) else {
        return Ok(None);
    };

    let start = read_packet(r).await?;
    if start.id != proto.login_start_id() {
        return Ok(None);
    }
    let request = proto.parse_login_start(&start.data)?;
    log(&format!("{} login start, protocol {client_protocol}, {mode:?} mode", request.name));

    if !valid_name(&request.name) {
        log(&format!("{} refused: invalid username", request.name));
        let mut body = Writer::new();
        body.string(&json!({ "text": "Invalid username" }).to_string());
        write_packet(w, proto.login_disconnect_id(), &body.into_bytes()).await?;
        return Ok(None);
    }

    let uuid = offline_uuid(&request.name);
    let native_payload = proto.encode_login_success(&uuid, &request.name)?;
    let Some(payload) = spellbook::translate_login(&request.name, client_protocol, &native_payload) else {
        return Ok(None);
    };
    write_packet(w, proto.login_success_id(), &payload).await?;

    let ack = read_packet(r).await?;
    if ack.id != proto.login_ack_id() {
        log(&format!("{} left before acknowledging login", request.name));
        return Ok(None);
    }
    log(&format!("{} logged in", request.name));
    Ok(Some(Player { name: request.name, uuid, mode }))
}

/// Prints a line tagged `[summoner]`.
fn log(msg: &str) {
    println!("[summoner] {msg}");
}

/// Java usernames: 1 to 16 characters of letters, digits, and underscores.
fn valid_name(name: &str) -> bool {
    (1..=16).contains(&name.len()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
