//! spellbook: login translation between client versions and spellcraft.
//!
//! Client versions are grouped into layouts by the fields their Login Success
//! packet carries and by whether they send Login Acknowledged. Spellcraft
//! speaks the native layout (767), and `translate_login` builds the payload for
//! whichever layout the client uses. Each layout is one jump from native, so
//! the log shows a group as a range, for example `767 -> 735-758`.
//!
//! Only login is translated. Clients from 1.20.2 (764) on move to the
//! configuration state after login. Clients before that move straight to
//! play, which spellcraft doesn't implement yet.

use incantation::{read_packet, write_packet, Reader, Writer};
use std::io;
use tokio::io::{AsyncRead, AsyncWrite};

const LOGIN_DISCONNECT: i32 = 0x00;
const LOGIN_START: i32 = 0x00;
const LOGIN_SUCCESS: i32 = 0x02;
const LOGIN_ACK: i32 = 0x03;

/// Protocol number spellcraft implements natively (Minecraft 1.21.1).
pub const NATIVE: i32 = 767;

/// Fields of Login Success for one group of client versions.
pub struct Layout {
    /// First and last protocol number in the group, inclusive.
    pub first: i32,
    pub last: i32,
    /// Login Success ends with an empty properties array.
    pub properties: bool,
    /// Login Success ends with a `strictErrorHandling` boolean.
    pub strict_error: bool,
    /// Login Success ends with a random 16-byte session UUID (26.2 on).
    pub session_id: bool,
    /// The client sends Login Acknowledged after Login Success.
    pub login_ack: bool,
}

/// Supported layouts, oldest first. Every version from 735 (1.16) to 777
/// (26.3) falls in one of these ranges.
pub static LAYOUTS: &[Layout] = &[
    Layout { first: 735, last: 758, properties: false, strict_error: false, session_id: false, login_ack: false },
    Layout { first: 759, last: 763, properties: true, strict_error: false, session_id: false, login_ack: false },
    Layout { first: 764, last: 765, properties: true, strict_error: false, session_id: false, login_ack: true },
    Layout { first: 766, last: 766, properties: true, strict_error: true, session_id: false, login_ack: true },
    Layout { first: 767, last: 767, properties: true, strict_error: true, session_id: false, login_ack: true },
    Layout { first: 768, last: 775, properties: true, strict_error: false, session_id: false, login_ack: true },
    Layout { first: 776, last: 777, properties: true, strict_error: false, session_id: true, login_ack: true },
];

/// The layout a client version uses.
pub fn layout_for(client_protocol: i32) -> Option<&'static Layout> {
    LAYOUTS
        .iter()
        .find(|l| (l.first..=l.last).contains(&client_protocol))
}

/// Native protocol to handle a client with, or `None` if unsupported.
pub fn native_for(client_protocol: i32) -> Option<i32> {
    layout_for(client_protocol).map(|_| NATIVE)
}

/// Whether the client sends Login Acknowledged, or `None` if unsupported.
pub fn expects_login_ack(client_protocol: i32) -> Option<bool> {
    layout_for(client_protocol).map(|l| l.login_ack)
}

/// Route from the native version to a client, for logs.
pub fn describe_route(client_protocol: i32) -> Option<String> {
    let layout = layout_for(client_protocol)?;
    if layout.first == NATIVE && layout.last == NATIVE {
        return Some(NATIVE.to_string());
    }
    Some(format!("{NATIVE} -> {}-{}", layout.first, layout.last))
}

/// Builds the Login Success payload for a client version.
/// Returns `None` if the version isn't supported.
pub fn login_success(client_protocol: i32, uuid: &[u8; 16], name: &str) -> Option<Vec<u8>> {
    let layout = layout_for(client_protocol)?;
    let mut w = Writer::new();
    w.uuid(uuid);
    w.string(name);
    if layout.properties {
        w.varint(0);
    }
    if layout.strict_error {
        w.bool(false);
    }
    if layout.session_id {
        w.uuid(&random_v4());
    }
    Some(w.into_bytes())
}

/// Prints a line tagged `[spellbook]`.
pub fn log(msg: &str) {
    println!("[spellbook] {msg}");
}

/// Builds a player's Login Success payload for their client version and logs
/// the route. Returns `None` if the version isn't supported.
pub fn translate_login(client_protocol: i32, uuid: &[u8; 16], name: &str) -> Option<Vec<u8>> {
    let Some(route) = describe_route(client_protocol) else {
        log(&format!("{name}: no layout for protocol {client_protocol}, login refused"));
        return None;
    };
    let out = login_success(client_protocol, uuid, name)?;
    log(&format!("{name}: client protocol {client_protocol}, route {route}"));
    Some(out)
}

fn random_v4() -> [u8; 16] {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let mut out = [0u8; 16];
    for chunk in out.chunks_mut(8) {
        let v = RandomState::new().build_hasher().finish().to_be_bytes();
        chunk.copy_from_slice(&v);
    }
    out[6] = out[6] & 0x0f | 0x40;
    out[8] = out[8] & 0x3f | 0x80;
    out
}

/// Reads Login Start and returns the player name. Login Start has the name
/// first in every supported version, so later fields are ignored. Returns
/// `None` if the packet isn't Login Start.
pub async fn read_login_start<R>(r: &mut R) -> io::Result<Option<String>>
where
    R: AsyncRead + Unpin,
{
    let packet = read_packet(r).await?;
    if packet.id != LOGIN_START {
        return Ok(None);
    }
    Ok(Some(Reader::new(&packet.data).string(16)?))
}

/// Sends Login Success for the client's layout. Returns `false`, sending
/// nothing, if the client version isn't supported.
pub async fn send_login_success<W>(w: &mut W, client_protocol: i32, uuid: &[u8; 16], name: &str) -> io::Result<bool>
where
    W: AsyncWrite + Unpin,
{
    let Some(payload) = translate_login(client_protocol, uuid, name) else {
        return Ok(false);
    };
    write_packet(w, LOGIN_SUCCESS, &payload).await?;
    Ok(true)
}

/// Waits for Login Acknowledged when the client's layout has one. Returns
/// `false` if the client sent something else. Clients before 1.20.2 send no
/// acknowledgement and go straight to play, so this returns `true` for them
/// without reading.
pub async fn read_login_ack<R>(r: &mut R, client_protocol: i32) -> io::Result<bool>
where
    R: AsyncRead + Unpin,
{
    if expects_login_ack(client_protocol) != Some(true) {
        return Ok(true);
    }
    let packet = read_packet(r).await?;
    Ok(packet.id == LOGIN_ACK)
}

/// Sends a Login Disconnect with a plain-text reason.
pub async fn send_disconnect<W>(w: &mut W, text: &str) -> io::Result<()>
where
    W: AsyncWrite + Unpin,
{
    let mut body = Writer::new();
    body.string(&serde_json::json!({ "text": text }).to_string());
    write_packet(w, LOGIN_DISCONNECT, &body.into_bytes()).await
}

#[cfg(test)]
mod tests {
    use super::*;

    const UUID: [u8; 16] = [7; 16];

    fn len(v: i32) -> usize {
        login_success(v, &UUID, "Steve").unwrap().len()
    }

    #[test]
    fn every_version_from_735_to_777_is_supported() {
        for v in 735..=777 {
            assert!(native_for(v).is_some(), "version {v}");
        }
        assert_eq!(native_for(734), None);
        assert_eq!(native_for(778), None);
    }

    #[test]
    fn layouts_do_not_overlap() {
        for v in 735..=777 {
            let count = LAYOUTS.iter().filter(|l| (l.first..=l.last).contains(&v)).count();
            assert_eq!(count, 1, "version {v}");
        }
    }

    #[test]
    fn payload_size_follows_fields() {
        // uuid(16) + name("Steve": 1 + 5) = 22 bytes before any optional field.
        assert_eq!(len(735), 22);
        assert_eq!(len(759), 23); // + empty properties
        assert_eq!(len(766), 24); // + strict flag
        assert_eq!(len(767), 24);
        assert_eq!(len(768), 23); // strict flag removed
        assert_eq!(len(776), 39); // + session UUID
    }

    #[test]
    fn login_ack_follows_layout() {
        assert_eq!(expects_login_ack(758), Some(false));
        assert_eq!(expects_login_ack(763), Some(false));
        assert_eq!(expects_login_ack(764), Some(true));
        assert_eq!(expects_login_ack(777), Some(true));
    }

    #[test]
    fn routes_name_the_group() {
        assert_eq!(describe_route(767).unwrap(), "767");
        assert_eq!(describe_route(740).unwrap(), "767 -> 735-758");
        assert_eq!(describe_route(777).unwrap(), "767 -> 776-777");
        assert_eq!(describe_route(778), None);
    }

    #[test]
    fn session_id_is_version_4() {
        let p = login_success(776, &UUID, "Steve").unwrap();
        let id = &p[p.len() - 16..];
        assert_eq!(id[6] & 0xf0, 0x40);
        assert_eq!(id[8] & 0xc0, 0x80);
    }
}
