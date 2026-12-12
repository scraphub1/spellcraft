//! Armour and elytra item IDs for 1.21.1, from minecraft-data. Right-clicking
//! one of these wears it in its inventory slot when that slot is empty.

use crate::roster::{CHEST_SLOT, FEET_SLOT, HEAD_SLOT, LEGS_SLOT};

/// The inventory slot an item is worn in, or `None` if it isn't armour.
pub fn armor_slot_for_item(item_id: i32) -> Option<usize> {
    match item_id {
        773 => Some(CHEST_SLOT), // elytra
        794 => Some(HEAD_SLOT), // turtle_helmet
        856 => Some(HEAD_SLOT), // leather_helmet
        857 => Some(CHEST_SLOT), // leather_chestplate
        858 => Some(LEGS_SLOT), // leather_leggings
        859 => Some(FEET_SLOT), // leather_boots
        860 => Some(HEAD_SLOT), // chainmail_helmet
        861 => Some(CHEST_SLOT), // chainmail_chestplate
        862 => Some(LEGS_SLOT), // chainmail_leggings
        863 => Some(FEET_SLOT), // chainmail_boots
        864 => Some(HEAD_SLOT), // iron_helmet
        865 => Some(CHEST_SLOT), // iron_chestplate
        866 => Some(LEGS_SLOT), // iron_leggings
        867 => Some(FEET_SLOT), // iron_boots
        868 => Some(HEAD_SLOT), // diamond_helmet
        869 => Some(CHEST_SLOT), // diamond_chestplate
        870 => Some(LEGS_SLOT), // diamond_leggings
        871 => Some(FEET_SLOT), // diamond_boots
        872 => Some(HEAD_SLOT), // golden_helmet
        873 => Some(CHEST_SLOT), // golden_chestplate
        874 => Some(LEGS_SLOT), // golden_leggings
        875 => Some(FEET_SLOT), // golden_boots
        876 => Some(HEAD_SLOT), // netherite_helmet
        877 => Some(CHEST_SLOT), // netherite_chestplate
        878 => Some(LEGS_SLOT), // netherite_leggings
        879 => Some(FEET_SLOT), // netherite_boots
        _ => None,
    }
}
