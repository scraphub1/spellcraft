//! Wire code shared by spellcraft and spellbook: VarInt, strings, packet
//! framing, and the handshake packet.

pub mod link;
pub mod log;
pub mod net;
pub use link::{Link, PacketRead, PacketWrite, Threshold};
pub use net::{BYTES_IN, BYTES_OUT, PACKETS_OUT};


pub use net::{read_packet, write_packet, Packet, Reader, Writer};

use std::io;

/// Handshake (0x00) fields. The same layout is used across all versions.
pub struct Handshake {
    pub protocol: i32,
    pub address: String,
    pub port: u16,
    pub next_state: i32,
}

impl Handshake {
    pub fn parse(data: &[u8]) -> io::Result<Self> {
        let mut r = Reader::new(data);
        Ok(Self {
            protocol: r.varint()?,
            address: r.string(255)?,
            port: r.u16()?,
            next_state: r.varint()?,
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.varint(self.protocol);
        w.string(&self.address);
        w.u16(self.port);
        w.varint(self.next_state);
        w.into_bytes()
    }
}
