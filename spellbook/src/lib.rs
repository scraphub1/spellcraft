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

use incantation::{read_packet, write_packet, PacketRead, PacketWrite, Reader, Writer};
use std::io;

const LOGIN_DISCONNECT: i32 = 0x00;
const LOGIN_START: i32 = 0x00;
const LOGIN_SUCCESS: i32 = 0x02;
/// Login (clientbound) Set Compression. Same ID in every supported version.
const SET_COMPRESSION: i32 = 0x03;
/// The compression threshold, set once from the settings before the server starts.
static COMPRESSION_THRESHOLD: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(256);

/// Sets the packet size at which compression starts. Zero or less turns it off.
pub fn set_compression_threshold(threshold: i32) {
    COMPRESSION_THRESHOLD.store(threshold, std::sync::atomic::Ordering::Relaxed);
}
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
    /// Spellbook can translate this group's play state, so clients can join.
    /// Only versions with `play: true` are advertised and accepted.
    pub play: bool,
}

/// Supported layouts, oldest first. Every version from 735 (1.16) to 777
/// (26.3) falls in one of these ranges.
pub static LAYOUTS: &[Layout] = &[
    Layout { first: 735, last: 758, properties: false, strict_error: false, session_id: false, login_ack: false, play: false },
    Layout { first: 759, last: 763, properties: true, strict_error: false, session_id: false, login_ack: false, play: false },
    Layout { first: 764, last: 765, properties: true, strict_error: false, session_id: false, login_ack: true, play: false },
    Layout { first: 766, last: 766, properties: true, strict_error: true, session_id: false, login_ack: true, play: false },
    Layout { first: 767, last: 767, properties: true, strict_error: true, session_id: false, login_ack: true, play: true },
    Layout { first: 768, last: 775, properties: true, strict_error: false, session_id: false, login_ack: true, play: false },
    Layout { first: 776, last: 777, properties: true, strict_error: false, session_id: true, login_ack: true, play: false },
];

/// The layout a client version uses.
pub fn layout_for(client_protocol: i32) -> Option<&'static Layout> {
    LAYOUTS
        .iter()
        .find(|l| (l.first..=l.last).contains(&client_protocol))
}

/// Whether clients of this version can join: login, configuration, and play
/// all work. Spellbook refuses other versions at login and doesn't advertise them.
pub fn joinable(client_protocol: i32) -> bool {
    layout_for(client_protocol).is_some_and(|l| l.play)
}

/// Every version spellbook can currently let join, oldest first. This is
/// discovered from the layouts, not listed by hand.
pub fn joinable_versions() -> Vec<i32> {
    LAYOUTS
        .iter()
        .filter(|l| l.play)
        .flat_map(|l| l.first..=l.last)
        .collect()
}

/// Native protocol to handle a joinable client with, or `None` if it can't join.
pub fn native_for(client_protocol: i32) -> Option<i32> {
    joinable(client_protocol).then_some(NATIVE)
}

/// Whether the client sends Login Acknowledged, or `None` if unsupported.
pub fn expects_login_ack(client_protocol: i32) -> Option<bool> {
    layout_for(client_protocol).map(|l| l.login_ack)
}

/// Protocol number to report in the server list for a client. A joinable
/// client gets its own number so it shows as compatible. Any other client gets
/// the native number, so it shows as incompatible and isn't offered this server.
pub fn advertised_protocol(client_protocol: i32) -> i32 {
    if joinable(client_protocol) {
        client_protocol
    } else {
        NATIVE
    }
}

/// Human-readable list of joinable versions for disconnect messages.
pub fn joinable_summary() -> String {
    let names: Vec<String> = joinable_versions().iter().map(|v| v.to_string()).collect();
    names.join(", ")
}

/// Game version name for a protocol number, as Minecraft names it.
/// `None` for numbers that aren't a known release, such as 740.
pub fn version_name(protocol: i32) -> Option<&'static str> {
    VERSION_NAMES.iter().find(|(p, _)| *p == protocol).map(|(_, n)| *n)
}

/// Release names for the protocol numbers in the supported range.
static VERSION_NAMES: &[(i32, &str)] = &[
    (735, "1.16"), (736, "1.16.1"), (751, "1.16.2"), (753, "1.16.3"), (754, "1.16.5"),
    (755, "1.17"), (756, "1.17.1"), (757, "1.18.1"), (758, "1.18.2"),
    (759, "1.19"), (760, "1.19.2"), (761, "1.19.3"), (762, "1.19.4"),
    (763, "1.20.1"), (764, "1.20.2"), (765, "1.20.4"), (766, "1.20.6"),
    (767, "1.21.1"), (768, "1.21.3"), (769, "1.21.4"), (770, "1.21.5"),
    (771, "1.21.6"), (772, "1.21.8"), (773, "1.21.10"), (774, "1.21.11"),
    (775, "26.1.2"), (776, "26.2"), (777, "26.3"),
];

/// Describes the joinable versions as ranges, for example "1.21 to 1.21.8". Contiguous protocol numbers form one
/// range, and separate ranges are joined with commas.
pub fn supported_range() -> String {
    let versions = joinable_versions();
    if versions.is_empty() {
        return "no versions".to_string();
    }
    let mut runs: Vec<(i32, i32)> = Vec::new();
    for v in versions {
        match runs.last_mut() {
            Some((_, last)) if *last + 1 == v => *last = v,
            _ => runs.push((v, v)),
        }
    }
    runs.iter()
        .map(|&(first, last)| {
            let name = |p: i32| version_name(p).map(str::to_string).unwrap_or_else(|| p.to_string());
            if first == last {
                name(first)
            } else {
                format!("{} to {}", name(first), name(last))
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The disconnect text for a client that can't join.
pub fn join_refusal(client_protocol: i32) -> String {
    let who = version_name(client_protocol)
        .map(str::to_string)
        .unwrap_or_else(|| client_protocol.to_string());
    format!("version {who} not compatible. try any of these versions: {}", supported_range())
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
    incantation::log_line!("[spellbook] {msg}");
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
    R: PacketRead,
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
    W: PacketWrite,
{
    let Some(payload) = translate_login(client_protocol, uuid, name) else {
        return Ok(false);
    };
    let threshold_value = COMPRESSION_THRESHOLD.load(std::sync::atomic::Ordering::Relaxed);
    if threshold_value > 0 {
        // Set Compression goes out uncompressed; everything after it is compressed.
        let mut threshold = Writer::new();
        threshold.varint(threshold_value);
        write_packet(w, SET_COMPRESSION, &threshold.into_bytes()).await?;
        w.enable_compression(threshold_value);
    }
    write_packet(w, LOGIN_SUCCESS, &payload).await?;
    Ok(true)
}

/// Waits for Login Acknowledged when the client's layout has one. Returns
/// `false` if the client sent something else. Clients before 1.20.2 send no
/// acknowledgement and go straight to play, so this returns `true` for them
/// without reading.
pub async fn read_login_ack<R>(r: &mut R, client_protocol: i32) -> io::Result<bool>
where
    R: PacketRead,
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
    W: PacketWrite,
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
    fn every_version_from_735_to_777_has_a_layout() {
        for v in 735..=777 {
            assert!(layout_for(v).is_some(), "version {v}");
        }
        assert_eq!(layout_for(734).is_none(), true);
        assert_eq!(layout_for(778).is_none(), true);
    }

    #[test]
    fn only_joinable_versions_are_advertised() {
        assert_eq!(joinable_versions(), vec![767]);
        assert!(joinable(767));
        assert!(!joinable(768));
        assert!(!joinable(740));
        assert_eq!(advertised_protocol(767), 767);
        assert_eq!(advertised_protocol(776), NATIVE);
        assert_eq!(advertised_protocol(47), NATIVE);
        assert_eq!(native_for(776), None);
        assert_eq!(native_for(767), Some(NATIVE));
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
    fn supported_range_groups_contiguous_protocols() {
        assert_eq!(supported_range(), "1.21.1");
    }

    #[test]
    fn refusal_names_the_client_version() {
        let msg = join_refusal(776);
        assert!(msg.starts_with("version 26.2 not compatible"), "{msg}");
        assert!(msg.ends_with("try any of these versions: 1.21.1"), "{msg}");
        assert!(join_refusal(763).contains("1.20.1"));
        assert!(join_refusal(47).starts_with("version 47 not compatible"));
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
