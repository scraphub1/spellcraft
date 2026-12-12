//! Armor and elytra item IDs for 1.21.1, from minecraft-data. Right-clicking
//! one of these equips it when the slot is empty.

use crate::roster::{WORN_CHEST, WORN_FEET, WORN_HEAD, WORN_LEGS};

/// The `worn` index an item equips into, or `None` if it isn't armor.
pub fn worn_slot_for_item(item_id: i32) -> Option<usize> {
    match item_id {
        773 => Some(WORN_CHEST), // elytra
        794 => Some(WORN_HEAD), // turtle_helmet
        856 => Some(WORN_HEAD), // leather_helmet
        857 => Some(WORN_CHEST), // leather_chestplate
        858 => Some(WORN_LEGS), // leather_leggings
        859 => Some(WORN_FEET), // leather_boots
        860 => Some(WORN_HEAD), // chainmail_helmet
        861 => Some(WORN_CHEST), // chainmail_chestplate
        862 => Some(WORN_LEGS), // chainmail_leggings
        863 => Some(WORN_FEET), // chainmail_boots
        864 => Some(WORN_HEAD), // iron_helmet
        865 => Some(WORN_CHEST), // iron_chestplate
        866 => Some(WORN_LEGS), // iron_leggings
        867 => Some(WORN_FEET), // iron_boots
        868 => Some(WORN_HEAD), // diamond_helmet
        869 => Some(WORN_CHEST), // diamond_chestplate
        870 => Some(WORN_LEGS), // diamond_leggings
        871 => Some(WORN_FEET), // diamond_boots
        872 => Some(WORN_HEAD), // golden_helmet
        873 => Some(WORN_CHEST), // golden_chestplate
        874 => Some(WORN_LEGS), // golden_leggings
        875 => Some(WORN_FEET), // golden_boots
        876 => Some(WORN_HEAD), // netherite_helmet
        877 => Some(WORN_CHEST), // netherite_chestplate
        878 => Some(WORN_LEGS), // netherite_leggings
        879 => Some(WORN_FEET), // netherite_boots
        _ => None,
    }
}
