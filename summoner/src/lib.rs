//! summoner: player logins.
//!
//! Offline mode is implemented. Online mode (Mojang authentication) and skins
//! will be added here. Login Start has the player name first in every version
//! from 735 on, so only the name is read. The packet that follows is built by
//! spellbook for the client's layout.

use incantation::{read_packet, write_packet, Reader, Writer};
use serde_json::json;
use std::io;
use tokio::io::{AsyncRead, AsyncWrite};

pub type Uuid = [u8; 16];

const LOGIN_DISCONNECT: i32 = 0x00;
const LOGIN_START: i32 = 0x00;
const LOGIN_SUCCESS: i32 = 0x02;
const LOGIN_ACK: i32 = 0x03;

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

/// Prints a line tagged `[summoner]`.
fn log(msg: &str) {
    println!("[summoner] {msg}");
}

/// Runs the login exchange. Returns the player on success, or `None` if the
/// login was refused or the client left. Errors are I/O or malformed packets.
pub async fn login<R, W>(r: &mut R, w: &mut W, client_protocol: i32, mode: Mode) -> io::Result<Option<Player>>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    if mode == Mode::Online {
        return Err(io::Error::new(io::ErrorKind::Unsupported, "online mode is not implemented yet"));
    }
    if spellbook::native_for(client_protocol).is_none() {
        log(&format!("unsupported protocol {client_protocol}, login refused"));
        return Ok(None);
    }

    let start = read_packet(r).await?;
    if start.id != LOGIN_START {
        return Ok(None);
    }
    let name = Reader::new(&start.data).string(16)?;
    log(&format!("{name} login start, protocol {client_protocol}, {mode:?} mode"));

    if !valid_name(&name) {
        log(&format!("{name} refused: invalid username"));
        let mut body = Writer::new();
        body.string(&json!({ "text": "Invalid username" }).to_string());
        write_packet(w, LOGIN_DISCONNECT, &body.into_bytes()).await?;
        return Ok(None);
    }

    let uuid = offline_uuid(&name);
    let Some(payload) = spellbook::translate_login(client_protocol, &uuid, &name) else {
        return Ok(None);
    };
    write_packet(w, LOGIN_SUCCESS, &payload).await?;

    // Clients before 1.20.2 send no Login Acknowledged and go straight to play.
    if spellbook::expects_login_ack(client_protocol) == Some(true) {
        let ack = read_packet(r).await?;
        if ack.id != LOGIN_ACK {
            log(&format!("{name} left before acknowledging login"));
            return Ok(None);
        }
    }
    log(&format!("{name} logged in"));
    Ok(Some(Player { name, uuid, mode }))
}

/// UUID that offline-mode servers assign: MD5 of "OfflinePlayer:<name>",
/// formatted as a version 3 UUID.
pub fn offline_uuid(name: &str) -> Uuid {
    let mut b = md5::compute(format!("OfflinePlayer:{name}")).0;
    b[6] = (b[6] & 0x0f) | 0x30;
    b[8] = (b[8] & 0x3f) | 0x80;
    b
}

/// Java usernames: 1 to 16 characters of letters, digits, and underscores.
fn valid_name(name: &str) -> bool {
    (1..=16).contains(&name.len()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
