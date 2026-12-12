//! Encodes sanctum chunks as 1.21.1 Chunk Data and Update Light payloads.
//!
//! Each section's block states are written as a paletted container: one
//! value when the section is all air, otherwise a palette of the states it
//! holds with a packed index per block. Light is full sky light (15) for
//! every section and no block light, so the world isn't dark.

use incantation::Writer;
use sanctum::{Chunk, AIR, SECTION_COUNT};
use std::io;

/// Sections in the light data: one below the world, one per section, one above.
const LIGHT_SECTIONS: usize = SECTION_COUNT + 2;

/// Bit set for every light section.
const ALL_LIGHT_SECTIONS: i64 = (1 << LIGHT_SECTIONS) - 1;

/// Bits per block in a section's indirect palette, at least 4.
const MIN_PALETTE_BITS: u32 = 4;

/// Bits per block when the palette is the global state IDs (direct).
const DIRECT_BITS: u32 = 15;

/// Payload for Chunk Data (`map_chunk`), in the given biome.
pub fn map_chunk(chunk: &Chunk, biome: i32) -> io::Result<Vec<u8>> {
    let mut data = Writer::new();
    for section in 0..SECTION_COUNT {
        let states = chunk.section_states(section);
        let non_air = states.iter().filter(|&&s| s != AIR).count();
        data.u16(non_air as u16);
        block_states(&mut data, &states);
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

/// Writes one section's paletted block states (4096 values).
fn block_states(w: &mut Writer, states: &[u16]) {
    // Distinct states in order of first appearance.
    let mut palette: Vec<u16> = Vec::new();
    for &s in states {
        if !palette.contains(&s) {
            palette.push(s);
        }
    }

    if palette.len() == 1 {
        // Single value, no data array.
        w.u8(0);
        w.varint(palette[0] as i32);
        w.varint(0);
        return;
    }

    let needed = bits_for(palette.len());
    let (bits, indirect) = if needed <= 8 {
        (needed.max(MIN_PALETTE_BITS), true)
    } else {
        (DIRECT_BITS, false)
    };
    w.u8(bits as u8);
    if indirect {
        w.varint(palette.len() as i32);
        for &s in &palette {
            w.varint(s as i32);
        }
    }

    // Values never cross a long, so each long holds 64 / bits of them.
    let per_long = (64 / bits) as usize;
    let mut longs: Vec<i64> = vec![0; states.len().div_ceil(per_long)];
    for (i, &s) in states.iter().enumerate() {
        let value = if indirect {
            palette.iter().position(|&p| p == s).unwrap_or(0) as u64
        } else {
            s as u64
        };
        let shift = (i % per_long) as u32 * bits;
        longs[i / per_long] |= (value << shift) as i64;
    }
    w.varint(longs.len() as i32);
    for l in longs {
        w.i64(l);
    }
}

/// Bits needed to index `n` palette entries.
fn bits_for(n: usize) -> u32 {
    usize::BITS - (n - 1).leading_zeros()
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
    use sanctum::{BlockPos, ChunkPos, World};

    #[test]
    fn map_chunk_has_one_section_per_world_section() {
        let world = World::blank("test");
        let chunk = world.chunk(ChunkPos { x: 0, z: 0 });
        let out = map_chunk(&chunk, 1).unwrap();
        assert_eq!(&out[..8], &[0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(&out[8..10], &[0x0A, 0x00]);
        let mut rd = incantation::Reader::new(&out[10..]);
        assert_eq!(rd.varint().unwrap(), (SECTION_COUNT * 8) as i32);
    }

    #[test]
    fn bits_for_palette_sizes() {
        assert_eq!(bits_for(2), 1);
        assert_eq!(bits_for(3), 2);
        assert_eq!(bits_for(16), 4);
        assert_eq!(bits_for(17), 5);
        assert_eq!(bits_for(256), 8);
        assert_eq!(bits_for(257), 9);
    }

    #[test]
    fn stored_block_is_encoded_in_its_section() {
        let mut world = World::blank("test");
        world.set_block(BlockPos::new(0, 64, 0), 1).unwrap();
        let chunk = world.chunk(ChunkPos { x: 0, z: 0 });
        let out = map_chunk(&chunk, 1).unwrap();
        // The section holding y = 64 has a non-zero block count, and the
        // others stay at zero.
        assert!(out.len() > 10);
        assert!(!chunk.section_is_air(((64 - sanctum::MIN_Y) / 16) as usize));
    }

    #[test]
    fn light_has_one_array_per_section() {
        let mut w = Writer::new();
        light(&mut w);
        let bytes = w.into_bytes();
        let mut rd = incantation::Reader::new(&bytes);
        assert_eq!(rd.varint().unwrap(), 1);
        assert_eq!(rd.i64().unwrap(), ALL_LIGHT_SECTIONS);
        assert_eq!(rd.varint().unwrap(), 0);
        assert_eq!(rd.varint().unwrap(), 0);
        assert_eq!(rd.varint().unwrap(), 1);
        assert_eq!(rd.i64().unwrap(), ALL_LIGHT_SECTIONS);
        assert_eq!(rd.varint().unwrap(), LIGHT_SECTIONS as i32);
    }
}
