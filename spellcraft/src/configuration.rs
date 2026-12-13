//! Configuration state for protocol 767 (1.21.1).
//!
//! After Login Acknowledged, the client enters configuration. The server:
//!   1. sends Select Known Packs, offering the core pack it already holds,
//!   2. reads the client's Select Known Packs and checks it has the core pack,
//!   3. sends Registry Data for each registry, with keys only,
//!   4. sends Feature Flags and Finish Configuration,
//!   5. reads Acknowledge Finish Configuration.
//!
//! Other client packets during configuration (client information, custom
//! payloads, pongs) are read and ignored.

use crate::registries::REGISTRIES;
use incantation::{read_packet, write_packet, Packet, PacketRead, PacketWrite, Reader, Writer};
use std::io;

// Clientbound IDs, protocol 767.
const DISCONNECT: i32 = 0x02;
const FINISH_CONFIGURATION: i32 = 0x03;
const REGISTRY_DATA: i32 = 0x07;
const FEATURE_FLAGS: i32 = 0x0C;
const SELECT_KNOWN_PACKS: i32 = 0x0E;

// Serverbound IDs, protocol 767.
const SERVERBOUND_SELECT_KNOWN_PACKS: i32 = 0x07;
const SERVERBOUND_FINISH_ACK: i32 = 0x03;
/// Client information (settings), sent during configuration.
const SERVERBOUND_SETTINGS: i32 = 0x00;

const CORE_PACK: (&str, &str, &str) = ("minecraft", "core", "1.21.1");

/// Client packets to skip while waiting for one we need. Stops a client
/// from holding the connection open by sending packets forever.
const MAX_IGNORED_PACKETS: usize = 64;

/// Runs the configuration state. Returns `Ok(true)` when the client has
/// acknowledged Finish Configuration, and `Ok(false)` if it refused: it
/// doesn't have the core pack.
pub async fn run<R, W>(r: &mut R, w: &mut W, skin_parts: &mut u8) -> io::Result<bool>
where
    R: PacketRead,
    W: PacketWrite,
{
    // 1. Offer the core pack.
    let mut offer = Writer::new();
    offer.varint(1);
    offer.string(CORE_PACK.0);
    offer.string(CORE_PACK.1);
    offer.string(CORE_PACK.2);
    write_packet(w, SELECT_KNOWN_PACKS, &offer.into_bytes()).await?;

    // 2. Read the client's answer.
    let answer = wait_for(r, SERVERBOUND_SELECT_KNOWN_PACKS, skin_parts).await?;
    if !known_core(&answer)? {
        send_disconnect(w, "This server needs the vanilla core pack").await?;
        return Ok(false);
    }

    // 3. Registry keys. Entries have no value, because the client has the core pack.
    for (registry, keys) in REGISTRIES {
        let mut body = Writer::new();
        body.string(registry);
        body.varint(keys.len() as i32);
        for key in keys.iter() {
            body.string(key);
            body.bool(false); // no NBT value
        }
        write_packet(w, REGISTRY_DATA, &body.into_bytes()).await?;
    }

    // 4. Feature flags and finish.
    let mut flags = Writer::new();
    flags.varint(1);
    flags.string("minecraft:vanilla");
    write_packet(w, FEATURE_FLAGS, &flags.into_bytes()).await?;
    write_packet(w, FINISH_CONFIGURATION, &[]).await?;

    // 5. Wait for the client to acknowledge.
    wait_for(r, SERVERBOUND_FINISH_ACK, skin_parts).await?;
    Ok(true)
}

/// Reads packets until one with `id` arrives, skipping others. Returns its payload.
async fn wait_for<R>(r: &mut R, id: i32, skin_parts: &mut u8) -> io::Result<Vec<u8>>
where
    R: PacketRead,
{
    for _ in 0..MAX_IGNORED_PACKETS {
        let packet: Packet = read_packet(r).await?;
        if packet.id == id {
            return Ok(packet.data);
        }
        if packet.id == SERVERBOUND_SETTINGS {
            // Client information: locale, view distance, chat flags, chat colours, then the skin parts.
            let mut rd = Reader::new(&packet.data);
            rd.string(16)?;
            rd.u8()?;
            rd.varint()?;
            rd.bool()?;
            *skin_parts = rd.u8()?;
        }
    }
    Err(io::Error::new(io::ErrorKind::InvalidData, format!("no packet {id:#04x} from client")))
}

/// Whether the client's Select Known Packs includes the core pack.
fn known_core(data: &[u8]) -> io::Result<bool> {
    let mut rd = Reader::new(data);
    let count = rd.varint()?;
    let mut found = false;
    for _ in 0..count.max(0) {
        let namespace = rd.string(64)?;
        let id = rd.string(64)?;
        let _version = rd.string(64)?;
        if namespace == CORE_PACK.0 && id == CORE_PACK.1 {
            found = true;
        }
    }
    Ok(found)
}

/// Disconnect with a text reason. In configuration the reason is an NBT text
/// component, sent here as a root string tag with no name.
async fn send_disconnect<W>(w: &mut W, text: &str) -> io::Result<()>
where
    W: PacketWrite,
{
    let mut body = Writer::new();
    body.bytes(&[0x08]); // TAG_String
    body.u16(text.len() as u16);
    body.bytes(text.as_bytes());
    write_packet(w, DISCONNECT, &body.into_bytes()).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registries_cover_the_capture() {
        assert_eq!(REGISTRIES.len(), 11);
        let total: usize = REGISTRIES.iter().map(|(_, keys)| keys.len()).sum();
        assert_eq!(total, 313);
        assert!(REGISTRIES.iter().any(|(name, _)| *name == "minecraft:dimension_type"));
    }

    #[test]
    fn detects_core_pack() {
        let mut w = Writer::new();
        w.varint(2);
        w.string("minecraft");
        w.string("core");
        w.string("1.21.1");
        w.string("other");
        w.string("pack");
        w.string("1");
        assert!(known_core(&w.into_bytes()).unwrap());

        let mut w = Writer::new();
        w.varint(1);
        w.string("other");
        w.string("pack");
        w.string("1");
        assert!(!known_core(&w.into_bytes()).unwrap());
    }
}
