//! spellbook: version translation for spellcraft.
//!
//! Client versions that share a login layout form a group. Every group is one
//! jump from the native version (767), so a client is reached in a single hop
//! no matter how many versions the group covers. The server calls `native_for`
//! to check whether it can handle a client, and `translate_login` to convert
//! the native Login Finished payload for that client.
//!
//! Only login is translated for now. Configuration and play packets have
//! different IDs in later versions, and spellcraft doesn't send them yet.

/// Protocol number spellcraft implements natively (Minecraft 1.21.1).
pub const NATIVE: i32 = 767;

/// Converts a Login Finished payload from the native layout to a group's layout.
pub type LoginConvert = fn(&[u8]) -> Vec<u8>;

/// A set of consecutive client versions that share one login layout.
pub struct Layout {
    /// First and last protocol number in the group, inclusive.
    pub versions: (i32, i32),
    pub login_success: LoginConvert,
}

/// Login Finished has no trailing `strictErrorHandling` boolean from 1.21.3
/// on. That boolean is the last byte of the native payload.
fn drop_strict_error_handling(payload: &[u8]) -> Vec<u8> {
    match payload.split_last() {
        Some((_, rest)) => rest.to_vec(),
        None => payload.to_vec(),
    }
}

/// From 26.2 (776), Login Finished ends with a random 16-byte session UUID
/// (version 4 format) after the profile.
fn drop_strict_then_session(payload: &[u8]) -> Vec<u8> {
    let mut out = drop_strict_error_handling(payload);
    let mut id = random_uuid();
    id[6] = id[6] & 0x0f | 0x40;
    id[8] = id[8] & 0x3f | 0x80;
    out.extend_from_slice(&id);
    out
}

fn random_uuid() -> [u8; 16] {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let mut out = [0u8; 16];
    for chunk in out.chunks_mut(8) {
        let v = RandomState::new().build_hasher().finish().to_be_bytes();
        chunk.copy_from_slice(&v);
    }
    out
}

/// Every supported layout. Add a version by extending a range, or add a new
/// group when its login layout differs from the others.
pub static LAYOUTS: &[Layout] = &[
    Layout { versions: (768, 775), login_success: drop_strict_error_handling },
    Layout { versions: (776, 777), login_success: drop_strict_then_session },
];

/// The layout group a client version belongs to.
pub fn layout_for(client_protocol: i32) -> Option<&'static Layout> {
    LAYOUTS
        .iter()
        .find(|l| (l.versions.0..=l.versions.1).contains(&client_protocol))
}

/// Native protocol to handle a client with, or `None` if unsupported.
pub fn native_for(client_protocol: i32) -> Option<i32> {
    if client_protocol == NATIVE {
        return Some(NATIVE);
    }
    layout_for(client_protocol).map(|_| NATIVE)
}

/// Route from the native version to a client, for logs. Versions in a group
/// share one jump, so a 768 to 775 client shows as "767 -> 768-775".
pub fn describe_route(client_protocol: i32) -> Option<String> {
    if client_protocol == NATIVE {
        return Some(NATIVE.to_string());
    }
    let layout = layout_for(client_protocol)?;
    Some(format!("{NATIVE} -> {}-{}", layout.versions.0, layout.versions.1))
}

/// Convert a native Login Finished payload for the given client version.
/// Returns `None` if the client isn't supported.
pub fn login_success(client_protocol: i32, native: &[u8]) -> Option<Vec<u8>> {
    if client_protocol == NATIVE {
        return Some(native.to_vec());
    }
    layout_for(client_protocol).map(|l| (l.login_success)(native))
}

/// Prints a line tagged `[spellbook]`.
pub fn log(msg: &str) {
    println!("[spellbook] {msg}");
}

/// Translates a player's Login Finished payload for their client version and
/// logs one summary line. Returns `None` if the client isn't supported.
pub fn translate_login(player: &str, client_protocol: i32, native: &[u8]) -> Option<Vec<u8>> {
    let Some(route) = describe_route(client_protocol) else {
        log(&format!("{player}: no layout for protocol {client_protocol}, login refused"));
        return None;
    };
    let out = login_success(client_protocol, native)?;
    log(&format!("{player}: client protocol {client_protocol}, route {route}"));
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_is_unchanged() {
        assert_eq!(login_success(767, &[1, 2, 3]), Some(vec![1, 2, 3]));
        assert_eq!(native_for(767), Some(767));
        assert_eq!(describe_route(767).unwrap(), "767");
    }

    #[test]
    fn group_members_share_one_jump() {
        for v in 768..=775 {
            assert_eq!(layout_for(v).unwrap().versions, (768, 775), "version {v}");
            assert_eq!(describe_route(v).unwrap(), "767 -> 768-775");
        }
        for v in 776..=777 {
            assert_eq!(describe_route(v).unwrap(), "767 -> 776-777");
        }
    }

    #[test]
    fn strict_flag_is_dropped_in_first_group() {
        assert_eq!(login_success(768, &[1, 2, 0]), Some(vec![1, 2]));
        assert_eq!(login_success(775, &[9, 1]), Some(vec![9]));
    }

    #[test]
    fn session_id_is_added_from_776_on() {
        let p776 = login_success(776, &[9, 1, 0]).unwrap();
        assert_eq!(p776.len(), 2 + 16);
        // The session UUID follows the 2 bytes left after the strict flag is dropped.
        assert_eq!(p776[2 + 6] & 0xf0, 0x40, "version 4 UUID");
        assert_eq!(p776[2 + 8] & 0xc0, 0x80, "RFC 4122 variant");
        assert_eq!(login_success(777, &[9]).unwrap().len(), 16);
    }

    #[test]
    fn unknown_versions_are_rejected() {
        assert_eq!(native_for(778), None);
        assert_eq!(native_for(47), None);
        assert_eq!(login_success(778, &[1]), None);
        assert_eq!(describe_route(778), None);
    }
}
