//! How long a block takes to break, following vanilla's formula: the tool's
//! speed divided by the block's hardness, then divided by 30 when the block can
//! be harvested and by 100 when it can't. Efficiency enchantments and status
//! effects are not counted yet, so the server accepts breaks a little early.

use crate::break_data::{BreakData, BREAK_TABLE};

/// Hardness of a block, or `None` if the block isn't known.
pub fn hardness(block: &str) -> Option<f32> {
    data(block).map(|d| d.hardness)
}

/// Ticks for a block to heal one crack level when nobody is breaking it: its
/// hardness times 10. `None` for blocks that can't be cracked (hardness 0 or less).
pub fn ticks_per_level(block: &str) -> Option<f64> {
    let h = hardness(block)?;
    (h > 0.0).then_some(h as f64 * 10.0)
}

fn data(block: &str) -> Option<&'static BreakData> {
    BREAK_TABLE.iter().find(|b| b.name == block)
}

/// The speed multiplier of a held item for mining a block of `kind`. Tools
/// count only for their own kind, so a pickaxe speeds up stone but not dirt.
fn tool_speed(item: &str, kind: &str) -> f64 {
    if kind.is_empty() || !item.ends_with(&format!("_{kind}")) {
        return 1.0;
    }
    let tier = item.split('_').next().unwrap_or("");
    match tier {
        "wooden" => 2.0,
        "stone" => 4.0,
        "iron" => 6.0,
        "diamond" => 8.0,
        "golden" => 12.0,
        "netherite" => 9.0,
        _ => 1.0,
    }
}

/// Game ticks to break `block` with the held item, given as its name and ID.
/// `Some(0.0)` means instant, and `None` means the block can't be broken.
pub fn break_ticks(block: &str, held: Option<(&str, i32)>) -> Option<f64> {
    let data = data(block)?;
    if data.hardness < 0.0 {
        return None;
    }
    if data.hardness == 0.0 {
        return Some(0.0);
    }
    let (item, id) = held.unwrap_or(("", -1));
    let speed = tool_speed(item, data.kind);
    let harvest = data.harvest.is_empty() || data.harvest.contains(&id);
    let per_tick = speed / data.hardness as f64 / if harvest { 30.0 } else { 100.0 };
    Some((1.0 / per_tick).ceil())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hand_stone_takes_150_ticks() {
        assert_eq!(break_ticks("stone", None), Some(150.0));
    }

    fn item_id(name: &str) -> i32 {
        crate::item_names::ITEM_IDS.iter().find(|(n, _)| *n == format!("minecraft:{name}")).unwrap().1
    }

    #[test]
    fn a_wooden_pickaxe_takes_about_23_ticks_on_stone() {
        let pickaxe = item_id("wooden_pickaxe");
        assert_eq!(break_ticks("stone", Some(("wooden_pickaxe", pickaxe))), Some(23.0));
    }

    #[test]
    fn dirt_is_fast_by_hand() {
        assert_eq!(break_ticks("dirt", None), Some(15.0));
    }

    #[test]
    fn unbreakable_and_instant_blocks() {
        assert_eq!(break_ticks("bedrock", None), None);
        assert_eq!(break_ticks("short_grass", None), Some(0.0)); // hardness 0 in the data is instant
    }

    #[test]
    fn a_tool_of_the_wrong_kind_does_not_speed_up() {
        let pickaxe = item_id("wooden_pickaxe");
        assert_eq!(break_ticks("dirt", Some(("wooden_pickaxe", pickaxe))), break_ticks("dirt", None));
    }
}
