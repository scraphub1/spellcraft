//! spellbook: version translation for spellcraft.
//!
//! Translations form a graph. Each `Edge` converts server-to-client packets
//! from one protocol version to the next. To reach a client, spellbook finds
//! the shortest chain of edges from the native version to the client's
//! version and applies them in order. A client can be reached by one direct
//! edge or by several chained edges, whichever is shorter.
//!
//! Only login is translated for now. Login layouts for 768 through 777 were
//! checked against the wiki's Game Profile definition and go-mcjava's server. Configuration and play packets have
//! different IDs in later versions, and spellcraft doesn't send them yet.

use std::collections::{HashMap, VecDeque};

/// Protocol number spellcraft implements natively (Minecraft 1.21.1).
pub const NATIVE: i32 = 767;

/// Converts a Login Success payload from one layout to the next.
pub type LoginConvert = fn(&[u8]) -> Vec<u8>;

pub struct Edge {
    pub from: i32,
    pub to: i32,
    pub login_success: LoginConvert,
}

/// Login Success has no trailing `strictErrorHandling` boolean from 1.21.3
/// on. That boolean is the last byte of the native payload.
fn drop_strict_error_handling(payload: &[u8]) -> Vec<u8> {
    match payload.split_last() {
        Some((_, rest)) => rest.to_vec(),
        None => payload.to_vec(),
    }
}

/// The layout didn't change between these versions.
fn same_layout(payload: &[u8]) -> Vec<u8> {
    payload.to_vec()
}

/// From 26.2 (776) Login Finished ends with a random 16-byte session UUID,
/// version 4 format, after the profile.
fn append_session_id(payload: &[u8]) -> Vec<u8> {
    let mut out = payload.to_vec();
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

/// All known translation steps. Add an edge for each pair of adjacent
/// versions that has verified protocol data. Add a longer edge only if a
/// direct conversion is cheaper than the chain.
pub static EDGES: &[Edge] = &[
    Edge { from: 767, to: 768, login_success: drop_strict_error_handling },
    Edge { from: 768, to: 769, login_success: same_layout },
    Edge { from: 769, to: 770, login_success: same_layout },
    Edge { from: 770, to: 771, login_success: same_layout },
    Edge { from: 771, to: 772, login_success: same_layout },
    Edge { from: 772, to: 773, login_success: same_layout },
    Edge { from: 773, to: 774, login_success: same_layout },
    Edge { from: 774, to: 775, login_success: same_layout },
    Edge { from: 775, to: 776, login_success: append_session_id },
    Edge { from: 776, to: 777, login_success: same_layout },
];

/// Shortest chain of edges from `from` to `to`, found by breadth-first
/// search. Returns an empty list when `from == to`, and `None` when there is
/// no route.
pub fn shortest_path(edges: &[Edge], from: i32, to: i32) -> Option<Vec<&Edge>> {
    if from == to {
        return Some(Vec::new());
    }
    // parent[v] = index into `edges` used to reach v
    let mut parent: HashMap<i32, usize> = HashMap::new();
    let mut seen = vec![from];
    let mut queue = VecDeque::from([from]);

    while let Some(node) = queue.pop_front() {
        for (i, e) in edges.iter().enumerate() {
            if e.from != node || seen.contains(&e.to) {
                continue;
            }
            seen.push(e.to);
            parent.insert(e.to, i);
            if e.to == to {
                let mut chain = Vec::new();
                let mut cur = to;
                while cur != from {
                    let idx = parent[&cur];
                    chain.push(&edges[idx]);
                    cur = edges[idx].from;
                }
                chain.reverse();
                return Some(chain);
            }
            queue.push_back(e.to);
        }
    }
    None
}

/// Native protocol to handle a client with, or `None` if no route exists.
pub fn native_for(client_protocol: i32) -> Option<i32> {
    shortest_path(EDGES, NATIVE, client_protocol).map(|_| NATIVE)
}

/// Human-readable route from the native version to a client, for logs.
/// Example: "767 -> 768 -> 769". Returns `None` if unreachable.
pub fn describe_route(client_protocol: i32) -> Option<String> {
    let chain = shortest_path(EDGES, NATIVE, client_protocol)?;
    let mut hops = vec![NATIVE.to_string()];
    hops.extend(chain.iter().map(|e| e.to.to_string()));
    Some(hops.join(" -> "))
}

/// Convert a native Login Success payload for the given client version.
/// Returns `None` if the client can't be reached.
pub fn login_success(client_protocol: i32, native: &[u8]) -> Option<Vec<u8>> {
    let chain = shortest_path(EDGES, NATIVE, client_protocol)?;
    Some(
        chain
            .iter()
            .fold(native.to_vec(), |payload, edge| (edge.login_success)(&payload)),
    )
}

/// Prints a line tagged `[spellbook]`.
pub fn log(msg: &str) {
    println!("[spellbook] {msg}");
}

/// Translates a player's Login Finished payload for their client version and
/// logs the route, the sizes, and both payloads in hex. Returns `None` if the
/// client can't be reached.
pub fn translate_login(player: &str, client_protocol: i32, native: &[u8]) -> Option<Vec<u8>> {
    let route = describe_route(client_protocol);
    let Some(route) = route else {
        log(&format!("{player}: no route to protocol {client_protocol}, login refused"));
        return None;
    };
    let out = login_success(client_protocol, native)?;
    log(&format!(
        "{player}: client protocol {client_protocol}, route {route}, login_finished {} -> {} bytes",
        native.len(),
        out.len()
    ));
    log(&format!("{player}: native payload {}", to_hex(native)));
    log(&format!("{player}: sent payload    {}", to_hex(&out)));
    Some(out)
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tag(p: &[u8]) -> Vec<u8> {
        let mut v = p.to_vec();
        v.push(0xAA);
        v
    }

    #[test]
    fn native_is_empty_path() {
        assert_eq!(shortest_path(EDGES, 767, 767).unwrap().len(), 0);
        assert_eq!(login_success(767, &[1, 2, 3]), Some(vec![1, 2, 3]));
    }

    #[test]
    fn direct_edge_is_one_hop() {
        let path = shortest_path(EDGES, 767, 768).unwrap();
        assert_eq!(path.len(), 1);
        assert_eq!(login_success(768, &[1, 2, 0]), Some(vec![1, 2]));
    }

    #[test]
    fn chained_versions_use_every_step() {
        // 767 -> 775 has no direct edge, so the path is the full chain.
        let path = shortest_path(EDGES, 767, 775).unwrap();
        assert_eq!(path.len(), 8);
        assert_eq!(login_success(775, &[9, 1]), Some(vec![9]));
    }

    #[test]
    fn shortest_path_prefers_direct_edge() {
        let edges = [
            Edge { from: 1, to: 2, login_success: tag },
            Edge { from: 2, to: 3, login_success: tag },
            Edge { from: 3, to: 4, login_success: tag },
            Edge { from: 1, to: 4, login_success: tag },
        ];
        let path = shortest_path(&edges, 1, 4).unwrap();
        assert_eq!(path.len(), 1);
        assert_eq!((path[0].from, path[0].to), (1, 4));
    }

    #[test]
    fn newest_versions_are_reachable() {
        assert_eq!(shortest_path(EDGES, 767, 777).unwrap().len(), 10);
        assert_eq!(native_for(776), Some(NATIVE));
    }

    #[test]
    fn session_id_is_added_from_776_on() {
        assert_eq!(login_success(775, &[9, 1]).unwrap().len(), 1);
        let p776 = login_success(776, &[9, 1, 0]).unwrap();
        assert_eq!(p776.len(), 2 + 16);
        // The session UUID follows the 2 bytes left after the strict flag is dropped: version nibble at byte 6, variant at byte 8.
        assert_eq!(p776[2 + 6] & 0xf0, 0x40, "version 4 UUID");
        assert_eq!(p776[2 + 8] & 0xc0, 0x80, "RFC 4122 variant");
        assert_eq!(login_success(777, &[9]).unwrap().len(), 16);
    }

    #[test]
    fn route_description_lists_hops() {
        assert_eq!(describe_route(768).unwrap(), "767 -> 768");
        assert_eq!(describe_route(767).unwrap(), "767");
        assert_eq!(describe_route(770).unwrap(), "767 -> 768 -> 769 -> 770");
        assert_eq!(describe_route(778), None);
    }

    #[test]
    fn unknown_versions_are_rejected() {
        assert_eq!(native_for(778), None);
        assert_eq!(native_for(47), None);
        assert_eq!(login_success(778, &[1]), None);
    }
}
