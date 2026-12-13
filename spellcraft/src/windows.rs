//! Windows for blocks that open a screen but keep no items: they hold items
//! while the window is open, and give them back when it closes.
//!
//! Window types are the menu registry IDs as a 1.21.1 client uses them. They
//! include the crafter (7), which shifts every window after it by one. Crafting
//! tables are handled separately, in roster.rs.

/// A window for one block. `container` is how many slots belong to the block,
/// before the player's inventory slots.
#[derive(Debug, PartialEq)]
pub struct WindowKind {
    pub block: &'static str,
    pub window_type: i32,
    pub container: usize,
    pub title: &'static str,
}

/// The (open, close) sound IDs for a container, from the 1.21.1 sound registry.
pub fn sounds(block: &str) -> Option<(i32, i32)> {
    Some(match block {
        "chest" | "trapped_chest" => (303, 301),
        "barrel" => (130, 129),
        "shulker_box" => (1242, 1241),
        "ender_chest" => (468, 467),
        _ => return None,
    })
}

/// The window ID these windows use. Crafting tables use window 1, and the debug
/// window uses 2.
pub const TEMP_WINDOW_ID: i32 = 3;

pub static WINDOWS: &[WindowKind] = &[
    // Containers that keep their items on the block (see `Roster::containers`).
    WindowKind { block: "chest", window_type: 2, container: 27, title: "Chest" },
    WindowKind { block: "trapped_chest", window_type: 2, container: 27, title: "Trapped Chest" },
    WindowKind { block: "barrel", window_type: 2, container: 27, title: "Barrel" },
    // Ender chests keep their items per player, not per block (see `Roster::stored`).
    WindowKind { block: "ender_chest", window_type: 2, container: 27, title: "Ender Chest" },
    WindowKind { block: "shulker_box", window_type: 2, container: 27, title: "Shulker Box" },
    WindowKind { block: "dispenser", window_type: 6, container: 9, title: "Dispenser" },
    WindowKind { block: "dropper", window_type: 6, container: 9, title: "Dropper" },
    WindowKind { block: "hopper", window_type: 16, container: 5, title: "Hopper" },
    WindowKind { block: "furnace", window_type: 14, container: 3, title: "Furnace" },
    WindowKind { block: "blast_furnace", window_type: 10, container: 3, title: "Blast Furnace" },
    WindowKind { block: "smoker", window_type: 22, container: 3, title: "Smoker" },
    WindowKind { block: "brewing_stand", window_type: 11, container: 5, title: "Brewing Stand" },
    // Blocks whose items are used up, not kept (the beacon's payment).
    WindowKind { block: "beacon", window_type: 9, container: 1, title: "Beacon" },
    WindowKind { block: "anvil", window_type: 8, container: 3, title: "Repair & Name" },
    WindowKind { block: "enchanting_table", window_type: 13, container: 2, title: "Enchant" },
    WindowKind { block: "grindstone", window_type: 15, container: 3, title: "Repair & Disenchant" },
    WindowKind { block: "smithing_table", window_type: 21, container: 4, title: "Upgrade Gear" },
    WindowKind { block: "stonecutter", window_type: 24, container: 2, title: "Stonecutter" },
    WindowKind { block: "loom", window_type: 18, container: 4, title: "Loom" },
    WindowKind { block: "cartography_table", window_type: 23, container: 3, title: "Cartography Table" },
];

/// The window a block opens, if it is one of these. Every shulker box colour
/// opens the shulker box window.
pub fn for_block(block: &str) -> Option<&'static WindowKind> {
    WINDOWS
        .iter()
        .find(|w| w.block == block || (w.block == "shulker_box" && block.ends_with("shulker_box")))
}

/// Maps a window slot to the player's inventory slot, for a window with
/// `container` slots of its own. Player slots 9 to 44 follow the container.
pub fn inventory_slot(window_slot: usize, container: usize) -> Option<usize> {
    if window_slot < container {
        return None;
    }
    let inv = window_slot - container + 9;
    (9..=44).contains(&inv).then_some(inv)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_slots_follow_the_container() {
        assert_eq!(inventory_slot(3, 3), Some(9)); // first main-inventory slot
        assert_eq!(inventory_slot(29, 3), Some(35)); // last main-inventory slot
        assert_eq!(inventory_slot(30, 3), Some(36)); // first hotbar slot
        assert_eq!(inventory_slot(38, 3), Some(44)); // last hotbar slot
        assert_eq!(inventory_slot(1, 3), None); // a container slot
        assert_eq!(inventory_slot(39, 3), None);
    }

    #[test]
    fn every_block_is_known_and_unique() {
        assert!(for_block("anvil").is_some());
        assert!(for_block("crafting_table").is_none()); // handled by the crafting grid
        assert_eq!(for_block("white_shulker_box").unwrap().block, "shulker_box");
        let mut blocks: Vec<&str> = WINDOWS.iter().map(|w| w.block).collect();
        blocks.sort();
        blocks.dedup();
        assert_eq!(blocks.len(), WINDOWS.len());
    }
}
