//! summoner: player logins.
//!
//! Decides who may join: offline or online mode, username rules, and UUIDs.
//! The login packets themselves are version-specific, so spellbook reads and
//! writes them. Online mode (Mojang authentication) and skins will be added
//! here.

use std::io;
pub mod skins;

use incantation::{PacketRead, PacketWrite};

pub type Uuid = [u8; 16];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Offline,
    Online,
}

pub struct Player {
    pub name: String,
    pub uuid: Uuid,
    pub mode: Mode,
    /// The player's Mojang skin, if their name is a Mojang account with one.
    pub textures: Option<skins::Textures>,
}

/// Prints a line tagged `[summoner]`.
fn log(msg: &str) {
    incantation::log_line!("[summoner] {msg}");
}

/// Runs the login exchange. Returns the player on success, or `None` if the
/// login was refused or the client left. Errors are I/O or malformed packets.
pub async fn login<R, W>(r: &mut R, w: &mut W, client_protocol: i32, mode: Mode) -> io::Result<Option<Player>>
where
    R: PacketRead,
    W: PacketWrite,
{
    if mode == Mode::Online {
        return Err(io::Error::new(io::ErrorKind::Unsupported, "online mode is not implemented yet"));
    }
    let Some(name) = spellbook::read_login_start(r).await? else {
        return Ok(None);
    };
    log(&format!("{name} login start"));

    if !spellbook::joinable(client_protocol) {
        log(&format!("{name} refused: protocol {client_protocol} can't join yet"));
        spellbook::send_disconnect(w, &spellbook::join_refusal(client_protocol)).await?;
        return Ok(None);
    }

    if !valid_name(&name) {
        log(&format!("{name} refused: invalid username"));
        spellbook::send_disconnect(w, "Invalid username").await?;
        return Ok(None);
    }

    let uuid = offline_uuid(&name);
    if !spellbook::send_login_success(w, client_protocol, &uuid, &name).await? {
        return Ok(None);
    }
    if !spellbook::read_login_ack(r, client_protocol).await? {
        log(&format!("{name} left before acknowledging login"));
        return Ok(None);
    }

    // Look the name up on Mojang, so the log can say whether it is a real account.
    let (account, textures) = skins::fetch(&name).await;
    let account = match (account, textures.is_some()) {
        (true, true) => "account detected, skin found",
        (true, false) => "account detected, no skin data",
        (false, _) => "no account detected",
    };
    log(&format!("{name} logged in, {account}"));
    Ok(Some(Player { name, uuid, mode, textures }))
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
