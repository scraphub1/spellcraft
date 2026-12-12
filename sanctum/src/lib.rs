//! sanctum: world management.
//!
//! For now this is a blank overworld: every block is air and there's no
//! terrain or saving. Blocks, chunks, and the spawn point are the shapes the
//! rest of the world code will build on.

/// Lowest and highest block Y in the overworld (1.18 and later).
pub const MIN_Y: i32 = -64;
pub const MAX_Y: i32 = 319;

/// Blocks along one side of a chunk.
pub const CHUNK_SIZE: i32 = 16;

/// Vertical sections in a chunk column (24 for the overworld).
pub const SECTION_COUNT: usize = ((MAX_Y - MIN_Y + 1) / CHUNK_SIZE) as usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    Air,
}

/// One 16 x 16 column of blocks, spanning the full world height.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chunk {
    pub pos: ChunkPos,
}

impl Chunk {
    pub fn block(&self, _pos: BlockPos) -> Block {
        Block::Air
    }

    /// Whether a section (0 is the bottom one) holds only air. Every section
    /// of a blank world is air.
    pub fn section_is_air(&self, _section: usize) -> bool {
        true
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    pub name: String,
    pub spawn: BlockPos,
}

impl World {
    /// A new world with no terrain, spawning at the origin one block above
    /// sea level.
    pub fn blank(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            spawn: BlockPos::new(0, 64, 0),
        }
    }

    pub fn min_y(&self) -> i32 {
        MIN_Y
    }

    pub fn max_y(&self) -> i32 {
        MAX_Y
    }

    /// The chunk at `pos`. Blank worlds have no stored chunks, so one is always returned.
    pub fn chunk(&self, pos: ChunkPos) -> Chunk {
        Chunk { pos }
    }

    /// The block at `pos`. Positions outside the world's height range are
    /// reported as air too, since nothing is stored there.
    pub fn block(&self, pos: BlockPos) -> Block {
        self.chunk(pos.chunk()).block(pos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_world_is_all_air() {
        let w = World::blank("test");
        assert_eq!(w.block(BlockPos::new(0, 0, 0)), Block::Air);
        assert_eq!(w.block(BlockPos::new(-1000, -64, 2500)), Block::Air);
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
}
