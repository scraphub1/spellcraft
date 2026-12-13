//! Crafting recipes, read from JSON by item name.
//!
//! The recipes come from `world/recipes.json` when that file exists, and
//! otherwise from `defaults/recipes.json`, which is built into the server.
//! Shaped recipes match a pattern anywhere in the 3x3 grid. Shapeless recipes
//! match the same items in any positions.

use crate::item_names::ITEM_IDS;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Where an editable world's recipes live, relative to the server's working directory.
pub const WORLD_RECIPES: &str = "world/recipes.json";

const DEFAULT_RECIPES: &str = include_str!("../../defaults/recipes.json");

#[derive(Clone, Debug, PartialEq)]
pub struct Recipe {
    pub kind: Kind,
    pub result_item: i32,
    pub result_count: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// Row-major cells, `None` for an empty cell.
    Shaped { width: usize, height: usize, cells: Vec<Option<i32>> },
    /// Item IDs in any order.
    Shapeless { ingredients: Vec<i32> },
}

fn item_id(name: &str) -> Result<i32, String> {
    static TABLE: OnceLock<HashMap<&'static str, i32>> = OnceLock::new();
    let table = TABLE.get_or_init(|| ITEM_IDS.iter().copied().collect());
    table.get(name).copied().ok_or_else(|| format!("unknown item {name}"))
}

/// Reads recipes from JSON text.
pub fn parse(text: &str) -> Result<Vec<Recipe>, String> {
    let values: Vec<Value> = serde_json::from_str(text).map_err(|e| e.to_string())?;
    values.iter().map(parse_one).collect()
}

fn parse_one(v: &Value) -> Result<Recipe, String> {
    let result = v.get("result").ok_or("recipe has no result")?;
    let result_item = item_id(result["item"].as_str().ok_or("result has no item")?)?;
    let result_count = result["count"].as_u64().unwrap_or(1) as u8;
    let kind = match v["type"].as_str() {
        Some("shaped") => {
            let rows: Vec<&str> = v["pattern"]
                .as_array()
                .ok_or("shaped recipe has no pattern")?
                .iter()
                .map(|r| r.as_str().unwrap_or(""))
                .collect();
            let keys = v["keys"].as_object().ok_or("shaped recipe has no keys")?;
            let height = rows.len();
            let width = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
            let mut cells = Vec::with_capacity(width * height);
            for row in &rows {
                for c in 0..width {
                    let ch = row.chars().nth(c).unwrap_or(' ');
                    cells.push(if ch == ' ' {
                        None
                    } else {
                        let name = keys.get(&ch.to_string()).and_then(Value::as_str).ok_or("pattern key not defined")?;
                        Some(item_id(name)?)
                    });
                }
            }
            Kind::Shaped { width, height, cells }
        }
        Some("shapeless") => {
            let ingredients = v["ingredients"]
                .as_array()
                .ok_or("shapeless recipe has no ingredients")?
                .iter()
                .map(|i| item_id(i.as_str().unwrap_or("")))
                .collect::<Result<Vec<_>, _>>()?;
            Kind::Shapeless { ingredients }
        }
        _ => return Err("recipe type must be shaped or shapeless".to_string()),
    };
    Ok(Recipe { kind, result_item, result_count })
}

/// The recipes in use: the world's file if it exists, otherwise the defaults.
pub fn load() -> Vec<Recipe> {
    if let Ok(text) = std::fs::read_to_string(WORLD_RECIPES) {
        match parse(&text) {
            Ok(recipes) => return recipes,
            Err(e) => incantation::log_error!("[spellcraft] {WORLD_RECIPES} is not valid ({e}); using defaults"),
        }
    }
    parse(DEFAULT_RECIPES).expect("built-in recipes are valid")
}

/// The result of a 3x3 grid, given as item IDs in row-major order (0 for
/// empty). Returns the item and count, or `None` if no recipe matches.
pub fn craft(recipes: &[Recipe], grid: &[i32; 9]) -> Option<(i32, u8)> {
    recipes.iter().find(|r| matches(&r.kind, grid)).map(|r| (r.result_item, r.result_count))
}

fn matches(kind: &Kind, grid: &[i32; 9]) -> bool {
    match kind {
        Kind::Shaped { width, height, cells } => {
            // The filled area of the grid, and the pattern's own size, must agree.
            let Some((min_r, min_c, max_r, max_c)) = filled_box(grid) else {
                return false;
            };
            if max_r - min_r + 1 != *height || max_c - min_c + 1 != *width {
                return false;
            }
            for r in 0..*height {
                for c in 0..*width {
                    let have = grid[(min_r + r) * 3 + (min_c + c)];
                    let want = cells[r * width + c];
                    if have != want.unwrap_or(0) {
                        return false;
                    }
                }
            }
            true
        }
        Kind::Shapeless { ingredients } => {
            let mut have: Vec<i32> = grid.iter().copied().filter(|&i| i != 0).collect();
            let mut want = ingredients.clone();
            have.sort_unstable();
            want.sort_unstable();
            have == want
        }
    }
}

/// The smallest rectangle containing every filled cell, as (row, col, row, col).
fn filled_box(grid: &[i32; 9]) -> Option<(usize, usize, usize, usize)> {
    let mut bounds: Option<(usize, usize, usize, usize)> = None;
    for (i, &item) in grid.iter().enumerate() {
        if item == 0 {
            continue;
        }
        let (r, c) = (i / 3, i % 3);
        bounds = Some(match bounds {
            None => (r, c, r, c),
            Some((a, b, d, e)) => (a.min(r), b.min(c), d.max(r), e.max(c)),
        });
    }
    bounds
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(name: &str) -> i32 {
        item_id(name).unwrap()
    }

    #[test]
    fn defaults_load() {
        let recipes = load();
        assert!(recipes.len() > 1000);
    }

    #[test]
    fn planks_from_a_log() {
        let recipes = load();
        let mut grid = [0; 9];
        grid[0] = id("minecraft:oak_log");
        assert_eq!(craft(&recipes, &grid), Some((id("minecraft:oak_planks"), 4)));
    }

    #[test]
    fn shaped_recipes_match_anywhere_in_the_grid() {
        let recipes = load();
        // Four planks in a 2x2 square make a crafting table, in the bottom-right corner.
        let planks = id("minecraft:oak_planks");
        let mut grid = [0; 9];
        grid[4] = planks;
        grid[5] = planks;
        grid[7] = planks;
        grid[8] = planks;
        assert_eq!(craft(&recipes, &grid), Some((id("minecraft:crafting_table"), 1)));
    }

    #[test]
    fn shapeless_recipes_ignore_position() {
        let recipes = parse(
            r#"[{"type":"shapeless","ingredients":["minecraft:dirt","minecraft:stone"],
                "result":{"item":"minecraft:cobblestone","count":2}}]"#,
        )
        .unwrap();
        let mut grid = [0; 9];
        grid[8] = id("minecraft:dirt");
        grid[2] = id("minecraft:stone");
        assert_eq!(craft(&recipes, &grid), Some((id("minecraft:cobblestone"), 2)));
        grid[2] = 0;
        assert_eq!(craft(&recipes, &grid), None);
    }

    #[test]
    fn unknown_items_are_rejected() {
        let err = parse(r#"[{"type":"shapeless","ingredients":["minecraft:nope"],"result":{"item":"minecraft:stone"}}]"#).unwrap_err();
        assert!(err.contains("unknown item"));
    }
}
