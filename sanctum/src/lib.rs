//! sanctum: world management.
//!
//! The overworld, held in memory. Blocks are stored as state IDs; anything
//! not stored is air. There's no terrain generation and no saving to disk yet.

use std::collections::HashMap;

/// Lowest and highest block Y in the overworld (1.18 and later).
pub const MIN_Y: i32 = -64;
pub const MAX_Y: i32 = 319;

/// Blocks along one side of a chunk.
pub const CHUNK_SIZE: i32 = 16;

/// Vertical sections in a chunk column (24 for the overworld).
pub const SECTION_COUNT: usize = ((MAX_Y - MIN_Y + 1) / CHUNK_SIZE) as usize;

/// Block state 0 is air in 1.21.1.
pub const AIR: u16 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlockPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChunkPos {
    pub x: i32,
    pub z: i32,
}

impl BlockPos {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    /// The chunk this block is in. Uses floor division, so negative
    /// coordinates map to the chunk on their west or north side.
    pub fn chunk(self) -> ChunkPos {
        ChunkPos {
            x: self.x.div_euclid(CHUNK_SIZE),
            z: self.z.div_euclid(CHUNK_SIZE),
        }
    }
}

/// One 16 x 16 column of blocks, spanning the full world height. Only
/// non-air blocks are stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chunk {
    pub pos: ChunkPos,
    blocks: HashMap<BlockPos, u16>,
}

impl Chunk {
    fn empty(pos: ChunkPos) -> Self {
        Self { pos, blocks: HashMap::new() }
    }

    /// The state ID at `pos`, or air.
    pub fn block(&self, pos: BlockPos) -> u16 {
        self.blocks.get(&pos).copied().unwrap_or(AIR)
    }

    /// Sets the state at `pos` and returns the previous state.
    fn set_block(&mut self, pos: BlockPos, state: u16) -> u16 {
        let old = self.block(pos);
        if state == AIR {
            self.blocks.remove(&pos);
        } else {
            self.blocks.insert(pos, state);
        }
        old
    }

    /// Whether a section (0 is the bottom one) holds only air.
    pub fn section_is_air(&self, section: usize) -> bool {
        let bottom = section_bottom(section);
        !self.blocks.keys().any(|p| p.y >= bottom && p.y < bottom + CHUNK_SIZE)
    }

    /// The 4096 state IDs in a section, in Minecraft's order: index is
    /// `(y * 16 + z) * 16 + x` with coordinates relative to the section.
    pub fn section_states(&self, section: usize) -> Vec<u16> {
        let bottom = section_bottom(section);
        let base_x = self.pos.x * CHUNK_SIZE;
        let base_z = self.pos.z * CHUNK_SIZE;
        let mut out = vec![AIR; 4096];
        for (pos, state) in &self.blocks {
            if pos.y >= bottom && pos.y < bottom + CHUNK_SIZE {
                let (x, y, z) = (pos.x - base_x, pos.y - bottom, pos.z - base_z);
                out[((y * 16 + z) * 16 + x) as usize] = *state;
            }
        }
        out
    }
}

fn section_bottom(section: usize) -> i32 {
    MIN_Y + section as i32 * CHUNK_SIZE
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    pub name: String,
    pub spawn: BlockPos,
    chunks: HashMap<ChunkPos, Chunk>,
}

impl World {
    /// A new world with no terrain, spawning at the origin one block above
    /// sea level.
    pub fn blank(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            spawn: BlockPos::new(0, 64, 0),
            chunks: HashMap::new(),
        }
    }

    pub fn min_y(&self) -> i32 {
        MIN_Y
    }

    pub fn max_y(&self) -> i32 {
        MAX_Y
    }

    /// A copy of the chunk at `pos`. Chunks without stored blocks are empty.
    pub fn chunk(&self, pos: ChunkPos) -> Chunk {
        self.chunks.get(&pos).cloned().unwrap_or_else(|| Chunk::empty(pos))
    }

    /// Whether `pos` is inside the world's height range.
    pub fn in_bounds(&self, pos: BlockPos) -> bool {
        pos.y >= MIN_Y && pos.y <= MAX_Y
    }

    /// The state ID at `pos`. Positions outside the height range are air.
    pub fn block(&self, pos: BlockPos) -> u16 {
        if !self.in_bounds(pos) {
            return AIR;
        }
        self.chunks.get(&pos.chunk()).map_or(AIR, |c| c.block(pos))
    }

    /// Sets the state at `pos` and returns the previous state, or `None` if
    /// `pos` is outside the world.
    pub fn set_block(&mut self, pos: BlockPos, state: u16) -> Option<u16> {
        if !self.in_bounds(pos) {
            return None;
        }
        let chunk = pos.chunk();
        let entry = self.chunks.entry(chunk).or_insert_with(|| Chunk::empty(chunk));
        Some(entry.set_block(pos, state))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_world_is_all_air() {
        let w = World::blank("test");
        assert_eq!(w.block(BlockPos::new(0, 0, 0)), AIR);
        assert_eq!(w.block(BlockPos::new(-1000, -64, 2500)), AIR);
    }

    #[test]
    fn spawn_is_inside_the_world() {
        let w = World::blank("test");
        assert!(w.spawn.y >= w.min_y() && w.spawn.y <= w.max_y());
    }

    #[test]
    fn chunk_lookup_uses_floor_division() {
        assert_eq!(BlockPos::new(0, 0, 0).chunk(), ChunkPos { x: 0, z: 0 });
        assert_eq!(BlockPos::new(15, 0, 15).chunk(), ChunkPos { x: 0, z: 0 });
        assert_eq!(BlockPos::new(16, 0, 16).chunk(), ChunkPos { x: 1, z: 1 });
        assert_eq!(BlockPos::new(-1, 0, -1).chunk(), ChunkPos { x: -1, z: -1 });
        assert_eq!(BlockPos::new(-16, 0, -17).chunk(), ChunkPos { x: -1, z: -2 });
    }

    #[test]
    fn overworld_has_24_sections() {
        assert_eq!(SECTION_COUNT, 24);
        assert!(World::blank("t").chunk(ChunkPos { x: 0, z: 0 }).section_is_air(SECTION_COUNT - 1));
    }

    #[test]
    fn chunks_report_their_position() {
        let w = World::blank("test");
        assert_eq!(w.chunk(ChunkPos { x: 3, z: -2 }).pos, ChunkPos { x: 3, z: -2 });
    }

    #[test]
    fn set_and_clear_a_block() {
        let mut w = World::blank("test");
        let p = BlockPos::new(-3, 70, 20);
        assert_eq!(w.set_block(p, 1), Some(AIR));
        assert_eq!(w.block(p), 1);
        assert!(!w.chunk(p.chunk()).section_is_air(((70 - MIN_Y) / CHUNK_SIZE) as usize));
        assert_eq!(w.set_block(p, AIR), Some(1));
        assert_eq!(w.block(p), AIR);
        assert!(w.chunk(p.chunk()).section_is_air(((70 - MIN_Y) / CHUNK_SIZE) as usize));
    }

    #[test]
    fn section_states_use_minecraft_order() {
        let mut w = World::blank("test");
        // Chunk (-1, 0), local x = 1, z = 2, y = 3 within section 4.
        let p = BlockPos::new(-16 + 1, MIN_Y + 4 * CHUNK_SIZE + 3, 2);
        w.set_block(p, 7);
        let states = w.chunk(ChunkPos { x: -1, z: 0 }).section_states(4);
        assert_eq!(states[((3 * 16 + 2) * 16 + 1) as usize], 7);
        assert_eq!(states.iter().filter(|&&s| s != AIR).count(), 1);
    }

    #[test]
    fn out_of_range_positions_are_rejected() {
        let mut w = World::blank("test");
        assert_eq!(w.set_block(BlockPos::new(0, MAX_Y + 1, 0), 1), None);
        assert_eq!(w.block(BlockPos::new(0, MAX_Y + 1, 0)), AIR);
    }
}
