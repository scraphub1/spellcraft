//! Encodes sanctum chunks as 1.21.1 Chunk Data and Update Light payloads.
//!
//! Every section is air, so each paletted container is a single value with
//! no data array. Light is full sky light (15) for every section and no block
//! light, so the blank world isn't dark.

use incantation::Writer;
use sanctum::{Chunk, SECTION_COUNT};
use std::io;

/// Air is block state 0 in 1.21.1.
const AIR_STATE: i32 = 0;

/// Sections in the light data: one below the world, one per section, one above.
const LIGHT_SECTIONS: usize = SECTION_COUNT + 2;

/// Bit set for every light section.
const ALL_LIGHT_SECTIONS: i64 = (1 << LIGHT_SECTIONS) - 1;

/// Payload for Chunk Data (`map_chunk`), for an all-air chunk in the given biome.
pub fn map_chunk(chunk: &Chunk, biome: i32) -> io::Result<Vec<u8>> {
    let mut data = Writer::new();
    for section in 0..SECTION_COUNT {
        if !chunk.section_is_air(section) {
            return Err(io::Error::new(io::ErrorKind::Unsupported, "only air chunks can be sent yet"));
        }
        data.u16(0); // non-air block count
        // Block states: one value, no data array.
        data.u8(0);
        data.varint(AIR_STATE);
        data.varint(0);
        // Biomes: one value, no data array.
        data.u8(0);
        data.varint(biome);
        data.varint(0);
    }
    let data = data.into_bytes();

    let pos = chunk.pos;
    let mut w = Writer::new();
    w.i32(pos.x);
    w.i32(pos.z);
    w.bytes(&[0x0A, 0x00]); // heightmaps: empty compound, unnamed root
    w.varint(data.len() as i32);
    w.bytes(&data);
    w.varint(0); // block entities
    light(&mut w);
    Ok(w.into_bytes())
}

/// Payload for Update Light (`update_light`), with the same light as `map_chunk`.
pub fn update_light(chunk: &Chunk) -> Vec<u8> {
    let mut w = Writer::new();
    w.varint(chunk.pos.x);
    w.varint(chunk.pos.z);
    light(&mut w);
    w.into_bytes()
}

/// Full sky light in every section, no block light.
fn light(w: &mut Writer) {
    // Sky light mask: every section has data. Empty-sky mask: none.
    w.varint(1);
    w.i64(ALL_LIGHT_SECTIONS);
    w.varint(0);
    // Block light: no data, every section empty.
    w.varint(0);
    w.varint(1);
    w.i64(ALL_LIGHT_SECTIONS);
    // Sky light arrays, one 2048-byte nibble array per section (all 15).
    w.varint(LIGHT_SECTIONS as i32);
    for _ in 0..LIGHT_SECTIONS {
        w.varint(2048);
        w.bytes(&[0xFF; 2048]);
    }
    // Block light arrays: none.
    w.varint(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use sanctum::{ChunkPos, World};

    #[test]
    fn map_chunk_has_one_section_per_world_section() {
        let world = World::blank("test");
        let chunk = world.chunk(ChunkPos { x: 0, z: 0 });
        let out = map_chunk(&chunk, 1).unwrap();
        // x, z (8) + heightmap nbt (2) + chunk data length varint (3 for ~24*8 bytes)
        // then 24 sections of 8 bytes each = 192 bytes of block/biome data.
        assert_eq!(&out[..8], &[0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(&out[8..10], &[0x0A, 0x00]);
        let mut rd = incantation::Reader::new(&out[10..]);
        assert_eq!(rd.varint().unwrap(), (SECTION_COUNT * 8) as i32);
    }

    #[test]
    fn light_has_one_array_per_section() {
        let mut w = Writer::new();
        light(&mut w);
        let bytes = w.into_bytes();
        // Sky-light arrays are preceded by their count, then 2048-byte arrays.
        let mut rd = incantation::Reader::new(&bytes);
        assert_eq!(rd.varint().unwrap(), 1); // sky mask length
        assert_eq!(rd.i64().unwrap(), ALL_LIGHT_SECTIONS);
        assert_eq!(rd.varint().unwrap(), 0); // empty sky mask
        assert_eq!(rd.varint().unwrap(), 0); // block light mask
        assert_eq!(rd.varint().unwrap(), 1); // empty block light mask length
        assert_eq!(rd.i64().unwrap(), ALL_LIGHT_SECTIONS);
        assert_eq!(rd.varint().unwrap(), LIGHT_SECTIONS as i32);
    }
}
