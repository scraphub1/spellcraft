//! Minecraft 1.21 (protocol 767).
//! Packet IDs and layouts should be checked against wiki.vg for this version.

use super::{LoginStart, Protocol, Uuid};
use incantation::net::{Reader, Writer};
use std::io;

pub struct V1_21;

impl Protocol for V1_21 {
    fn number(&self) -> i32 {
        767
    }

    fn name(&self) -> &'static str {
        "1.21"
    }

    fn login_start_id(&self) -> i32 {
        0x00
    }

    fn login_success_id(&self) -> i32 {
        0x02
    }

    fn login_ack_id(&self) -> i32 {
        0x03
    }

    fn login_disconnect_id(&self) -> i32 {
        0x00
    }

    fn parse_login_start(&self, data: &[u8]) -> io::Result<LoginStart> {
        // Login Start: name (String, max 16), player UUID (ignored in offline mode).
        let mut r = Reader::new(data);
        let name = r.string(16)?;
        Ok(LoginStart { name })
    }

    fn encode_login_success(&self, uuid: &Uuid, name: &str) -> io::Result<Vec<u8>> {
        // Login Success: UUID, username, property count, strict error handling flag.
        let mut w = Writer::new();
        w.uuid(uuid);
        w.string(name);
        w.varint(0);
        w.bool(false);
        Ok(w.into_bytes())
    }
}
