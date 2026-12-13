//! Block states for a placed block, chosen the way vanilla does it from the
//! clicked face, the cursor height on that face, and the placer's look direction.
//!
//! Vanilla face numbers: 0 bottom, 1 top, 2 north, 3 south, 4 west, 5 east.

use crate::block_states::{BlockStates, BLOCK_STATES_TABLE};

/// The state table entry that contains `state`.
pub fn entry_for_state(state: u16) -> Option<&'static BlockStates> {
    BLOCK_STATES_TABLE.iter().find(|b| (b.min..=b.max).contains(&state))
}

/// Property value indices for a state, in property order.
fn decode(entry: &BlockStates, state: u16) -> Vec<u16> {
    let mut rest = state - entry.min;
    let mut indices = vec![0u16; entry.properties.len()];
    for (i, p) in entry.properties.iter().enumerate().rev() {
        indices[i] = rest % p.count;
        rest /= p.count;
    }
    indices
}

/// The state ID for a set of property value indices.
fn encode(entry: &BlockStates, indices: &[u16]) -> u16 {
    let mut value = 0u16;
    for (p, &i) in entry.properties.iter().zip(indices) {
        value = value * p.count + i;
    }
    entry.min + value
}

/// Name of a property's value in a state, if the property lists its values.
pub fn property_value(state: u16, name: &str) -> Option<&'static str> {
    let entry = entry_for_state(state)?;
    let indices = decode(entry, state);
    let (i, p) = entry.properties.iter().enumerate().find(|(_, p)| p.name == name)?;
    p.values.get(indices[i] as usize).copied()
}

/// The horizontal direction the player is looking, as a facing name.
fn look_facing(yaw: f32) -> &'static str {
    // Minecraft yaw 0 is south (+z), and 90 is west (-x).
    let rad = yaw.to_radians();
    let (dx, dz) = (-rad.sin(), rad.cos());
    if dx.abs() > dz.abs() {
        if dx > 0.0 { "east" } else { "west" }
    } else if dz > 0.0 {
        "south"
    } else {
        "north"
    }
}

fn opposite(facing: &str) -> &'static str {
    match facing {
        "north" => "south",
        "south" => "north",
        "east" => "west",
        _ => "east",
    }
}

/// Half or slab position: a click on the bottom face places the top half, a
/// click on the top face places the bottom half, and a side click follows the
/// cursor height.
fn vertical_half(face: i32, cursor_y: f32) -> &'static str {
    match face {
        0 => "top",
        1 => "bottom",
        _ if cursor_y > 0.5 => "top",
        _ => "bottom",
    }
}

/// The offset of a horizontal facing name, as (x, y, z).
fn facing_offset(facing: &str) -> (i32, i32, i32) {
    match facing {
        "north" => (0, 0, -1),
        "south" => (0, 0, 1),
        "west" => (-1, 0, 0),
        _ => (1, 0, 0),
    }
}

fn negate((x, y, z): (i32, i32, i32)) -> (i32, i32, i32) {
    (-x, -y, -z)
}

fn property_index(entry: &BlockStates, indices: &mut [u16], name: &str, value: &str) -> Option<()> {
    let (i, p) = entry.properties.iter().enumerate().find(|(_, p)| p.name == name)?;
    indices[i] = p.values.iter().position(|v| *v == value)? as u16;
    Some(())
}

/// For a two-block item, the second position and its state, given the state
/// placed at the clicked position. Doors place the upper half above, and beds
/// place the head beside the foot, in the direction the bed faces. Returns
/// `None` for single blocks.
pub fn second_half(state: u16) -> Option<((i32, i32, i32), u16)> {
    let entry = entry_for_state(state)?;
    let mut indices = decode(entry, state);
    if entry.name.ends_with("_door") {
        if property_value(state, "half")? != "lower" {
            return None;
        }
        property_index(entry, &mut indices, "half", "upper")?;
        return Some(((0, 1, 0), encode(entry, &indices)));
    }
    if entry.name.ends_with("_bed") {
        if property_value(state, "part")? != "foot" {
            return None;
        }
        property_index(entry, &mut indices, "part", "head")?;
        let offset = facing_offset(property_value(state, "facing")?);
        return Some((offset, encode(entry, &indices)));
    }
    None
}

/// The block name for a state, such as "crafting_table".
pub fn block_name(state: u16) -> Option<&'static str> {
    entry_for_state(state).map(|e| e.name)
}

/// Whether a block can be placed over: air, liquids, and plants or snow that a player breaks in an instant.
pub fn replaceable(state: u16) -> bool {
    if state == sanctum::AIR {
        return true;
    }
    matches!(
        block_name(state),
        Some(
            "water" | "lava" | "snow" | "grass" | "short_grass" | "tall_grass" | "fern" | "large_fern"
                | "dead_bush" | "seagrass" | "tall_seagrass"
        )
    )
}

/// Whether a state is a door (either half). Doors are thin, so they may be
/// placed where a player stands.
pub fn is_door(state: u16) -> bool {
    entry_for_state(state).is_some_and(|e| e.name.ends_with("_door"))
}

/// A boolean property's value. Booleans have no listed values: index 0 is true.
pub fn bool_property(state: u16, name: &str) -> Option<bool> {
    let entry = entry_for_state(state)?;
    let indices = decode(entry, state);
    let (i, p) = entry.properties.iter().enumerate().find(|(_, p)| p.name == name)?;
    if p.count != 2 || !p.values.is_empty() {
        return None;
    }
    Some(indices[i] == 0)
}

/// The vertical extent of a block state's collision shape, from the block's bottom, as (min, max)
/// in blocks, from the generated table. `None` means no collision, so a player can stand in it.
#[cfg(test)]
pub fn collision_y(state: u16) -> Option<(f64, f64)> {
    crate::collision_shapes::y_extent(state)
}

/// Sets a property to one of its values by name. `None` if the property or value doesn't exist.
pub fn with_property(state: u16, name: &str, value: &str) -> Option<u16> {
    let entry = entry_for_state(state)?;
    let mut indices = decode(entry, state);
    let (i, p) = entry.properties.iter().enumerate().find(|(_, p)| p.name == name)?;
    indices[i] = p.values.iter().position(|v| *v == value)? as u16;
    Some(encode(entry, &indices))
}

/// The face opposite `face`. Down and up, north and south, west and east are pairs.
pub fn opposite_face(face: i32) -> i32 {
    match face {
        0 => 1,
        1 => 0,
        f if f % 2 == 0 => f + 1,
        f => f - 1,
    }
}

/// The slab state after a slab of the same kind is placed into `target`, entering its
/// `face`. A bottom slab's open face is its top, and a top slab's is its bottom. A side
/// face counts when the placement is in the open half (above a bottom slab, below a top one).
pub fn double_slab(target: u16, held: u16, face: i32, cursor_y: f32) -> Option<u16> {
    let name = block_name(target)?;
    if !name.ends_with("_slab") || block_name(held) != Some(name) {
        return None;
    }
    let (open_face, open_half) = match property_value(target, "type")? {
        "bottom" => (1, cursor_y > 0.5),
        "top" => (0, cursor_y < 0.5),
        _ => return None,
    };
    let side = face >= 2;
    if face != open_face && !(side && open_half) {
        return None;
    }
    with_property(target, "type", "double")
}

/// Sets a boolean property.
pub fn with_bool(state: u16, name: &str, value: bool) -> u16 {
    let entry = entry_for_state(state).unwrap();
    let mut indices = decode(entry, state);
    let (i, _) = entry.properties.iter().enumerate().find(|(_, p)| p.name == name).unwrap();
    indices[i] = if value { 0 } else { 1 };
    encode(entry, &indices)
}

/// The state after a right-click toggles it: a trapdoor opens or closes, and a
/// lever switches on or off. Returns `None` for blocks that don't toggle.
/// Doors are toggled by `door_toggle`, since both halves change together.
pub fn toggled(state: u16) -> Option<u16> {
    let entry = entry_for_state(state)?;
    if entry.name.ends_with("trapdoor") {
        let open = bool_property(state, "open")?;
        return Some(with_bool(state, "open", !open));
    }
    if entry.name == "lever" {
        let powered = bool_property(state, "powered")?;
        return Some(with_bool(state, "powered", !powered));
    }
    None
}

/// Whether a state is a full 1x1x1 block.
pub fn is_full(state: u16) -> bool {
    entry_for_state(state).is_some_and(|e| e.full)
}

/// The offsets to a door's left and right, from its lower half. These follow
/// the door's facing, so the left is the side a player facing the door sees on
/// their left.
pub fn door_sides(state: u16) -> Option<((i32, i32, i32), (i32, i32, i32))> {
    let facing = property_value(state, "facing")?;
    let left = match facing {
        "north" => (-1, 0, 0),
        "south" => (1, 0, 0),
        "east" => (0, 0, -1),
        _ => (0, 0, 1),
    };
    Some((left, negate(left)))
}

/// Sets a door's hinge. When one side has more full blocks beside the door
/// (`left_full` and `right_full`, counted over both halves, 0 to 2 each), the
/// hinge goes on that side. Otherwise it goes on the side of the clicked face
/// the cursor is on. The upper half copies the hinge when it's placed.
pub fn door_hinge(state: u16, cursor_x: f32, cursor_z: f32, left_full: u8, right_full: u8) -> u16 {
    let Some(entry) = entry_for_state(state) else {
        return state;
    };
    if !entry.name.ends_with("_door") {
        return state;
    }
    let Some(facing) = property_value(state, "facing") else {
        return state;
    };
    let on_left = if left_full != right_full {
        left_full > right_full
    } else {
        // Along the face, the axis that runs left to right for this facing.
        let lateral = if facing == "north" || facing == "south" { cursor_x } else { cursor_z };
        match facing {
            "north" | "east" => lateral < 0.5,
            _ => lateral > 0.5,
        }
    };
    let mut indices = decode(entry, state);
    let hinge = if on_left { "left" } else { "right" };
    let _ = property_index(entry, &mut indices, "hinge", hinge);
    encode(entry, &indices)
}

/// For breaking: the offset from a block to its other half, or `None` for a
/// single block. The offset points from the block that was broken to its partner.
pub fn partner_offset(state: u16) -> Option<(i32, i32, i32)> {
    let entry = entry_for_state(state)?;
    if entry.name.ends_with("_door") {
        return match property_value(state, "half")? {
            "lower" => Some((0, 1, 0)),
            _ => Some((0, -1, 0)),
        };
    }
    if entry.name.ends_with("_bed") {
        let offset = facing_offset(property_value(state, "facing")?);
        return match property_value(state, "part")? {
            "foot" => Some(offset),
            _ => Some(negate(offset)),
        };
    }
    None
}

/// Whether two states are the same block, ignoring their properties.
pub fn same_block(a: u16, b: u16) -> bool {
    match (entry_for_state(a), entry_for_state(b)) {
        (Some(x), Some(y)) => x.name == y.name,
        _ => false,
    }
}

/// The state to place for `item_state` (the item's default block state), given
/// how it was placed. Properties not listed here keep the item's default.
#[cfg(test)]
pub fn state_for_placement(item_state: u16, face: i32, cursor_y: f32, yaw: f32) -> u16 {
    state_for_placement_at(item_state, face, cursor_y, yaw, 0.0)
}

fn opposite_facing(facing: &str) -> &'static str {
    match facing {
        "north" => "south",
        "south" => "north",
        "east" => "west",
        "west" => "east",
        "up" => "down",
        _ => "up",
    }
}

/// The look direction as one of the six facings, nearest to where the player looks.
/// Vanilla's dispensers and barrels use this, so they can face up or down.
fn nearest_look_facing(yaw: f32, pitch: f32) -> &'static str {
    let (yaw, pitch) = (yaw.to_radians(), pitch.to_radians());
    let (dx, dy, dz) = (-yaw.sin() * pitch.cos(), -pitch.sin(), yaw.cos() * pitch.cos());
    let (ax, ay, az) = (dx.abs(), dy.abs(), dz.abs());
    if ay >= ax && ay >= az {
        if dy > 0.0 { "up" } else { "down" }
    } else if ax >= az {
        if dx > 0.0 { "east" } else { "west" }
    } else if dz > 0.0 {
        "south"
    } else {
        "north"
    }
}

/// The facing for a clicked face: 0 down, 1 up, 2 north, 3 south, 4 west, 5 east.
fn face_facing(face: i32) -> &'static str {
    match face {
        0 => "down",
        1 => "up",
        2 => "north",
        3 => "south",
        4 => "west",
        _ => "east",
    }
}

/// The facing a block gets from the player's view: horizontal facings turn
/// 90 degrees clockwise for anvils, and face the player for the rest.
fn clockwise(facing: &str) -> &'static str {
    match facing {
        "north" => "east",
        "east" => "south",
        "south" => "west",
        _ => "north",
    }
}

/// The same as `state_for_placement`, with the player's pitch too, so dispensers
/// and barrels can face up or down.
pub fn state_for_placement_at(item_state: u16, face: i32, cursor_y: f32, yaw: f32, pitch: f32) -> u16 {
    let Some(entry) = entry_for_state(item_state) else {
        return item_state;
    };
    let mut indices = decode(entry, item_state);
    let is_stairs = entry.name.ends_with("_stairs");
    let is_trapdoor = entry.name.ends_with("trapdoor");
    let is_slab = entry.name.ends_with("_slab");
    let is_door = entry.name.ends_with("_door");
    let is_lever = entry.name == "lever";
    let is_bed = entry.name.ends_with("_bed");
    let faces_player = is_stairs || is_trapdoor || is_door || is_bed;
    let is_door = entry.name.ends_with("_door");

    for (i, p) in entry.properties.iter().enumerate() {
        let wanted: Option<&str> = match p.name {
            "axis" => Some(match face {
                0 | 1 => "y",
                2 | 3 => "z",
                _ => "x",
            }),
            "facing" if entry.name == "ladder" => match face {
                2 => Some("north"),
                3 => Some("south"),
                4 => Some("west"),
                5 => Some("east"),
                _ => None,
            },
            // Grindstones sit on the block they're placed on, hang from a ceiling, or attach to a wall.
            "face" if entry.name == "grindstone" => Some(match face {
                0 => "ceiling",
                1 => "floor",
                _ => "wall",
            }),
            "facing" if entry.name == "grindstone" => Some(match face {
                2..=5 => face_facing(face),
                _ => look_facing(yaw),
            }),
            // Anvils turn the look direction 90 degrees clockwise.
            "facing" if entry.name == "anvil" => Some(clockwise(look_facing(yaw))),
            // Hoppers point into the block they're placed against, or down.
            "facing" if entry.name == "hopper" => Some(match face {
                2 => "south",
                3 => "north",
                4 => "east",
                5 => "west",
                _ => "down",
            }),
            // Droppers, dispensers, and barrels face the player, up or down as they look.
            "facing" if matches!(entry.name, "dropper" | "dispenser" | "barrel") => {
                Some(opposite_facing(nearest_look_facing(yaw, pitch)))
            }
            // Shulker boxes open out from the side that was clicked.
            "facing" if entry.name.ends_with("shulker_box") => Some(face_facing(face)),
            "face" if is_lever => Some(match face {
                0 => "ceiling",
                1 => "floor",
                _ => "wall",
            }),
            "facing" if is_lever => Some(match face {
                2 => "north",
                3 => "south",
                4 => "west",
                5 => "east",
                _ => look_facing(yaw),
            }),
            "facing" if faces_player => Some(look_facing(yaw)),
            "facing" => Some(opposite(look_facing(yaw))),
            "half" if is_door => Some("lower"),
            "part" if is_bed => Some("foot"),
            "half" if is_stairs || is_trapdoor => Some(vertical_half(face, cursor_y)),
            "type" if is_slab => Some(match vertical_half(face, cursor_y) {
                "top" => "top",
                _ => "bottom",
            }),
            _ => None,
        };
        if let Some(value) = wanted {
            if let Some(index) = p.values.iter().position(|v| *v == value) {
                indices[i] = index as u16;
            }
        }
    }
    encode(entry, &indices)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::default_state;

    fn default(name: &str) -> u16 {
        default_state(name).unwrap()
    }

    #[test]
    fn logs_follow_the_clicked_face() {
        let log = default("oak_log");
        assert_eq!(property_value(state_for_placement(log, 0, 0.5, 0.0), "axis"), Some("y"));
        assert_eq!(property_value(state_for_placement(log, 2, 0.5, 0.0), "axis"), Some("z"));
        assert_eq!(property_value(state_for_placement(log, 4, 0.5, 0.0), "axis"), Some("x"));
    }

    #[test]
    fn stairs_face_the_placer_and_follow_the_cursor() {
        let stairs = default("oak_stairs");
        // yaw 0 looks south, so stairs face south.
        assert_eq!(property_value(state_for_placement(stairs, 2, 0.2, 0.0), "facing"), Some("south"));
        assert_eq!(property_value(state_for_placement(stairs, 2, 0.8, 0.0), "half"), Some("top"));
        assert_eq!(property_value(state_for_placement(stairs, 2, 0.2, 0.0), "half"), Some("bottom"));
        assert_eq!(property_value(state_for_placement(stairs, 1, 0.2, 0.0), "half"), Some("bottom"));
        assert_eq!(property_value(state_for_placement(stairs, 0, 0.2, 0.0), "half"), Some("top"));
    }

    #[test]
    fn furnaces_face_back_at_the_placer() {
        let furnace = default("furnace");
        // yaw 0 looks south, so the furnace faces north, back towards the placer.
        assert_eq!(property_value(state_for_placement(furnace, 2, 0.5, 0.0), "facing"), Some("north"));
        // yaw 90 looks west, so the furnace faces east.
        assert_eq!(property_value(state_for_placement(furnace, 2, 0.5, 90.0), "facing"), Some("east"));
    }

    #[test]
    fn slabs_follow_the_cursor() {
        let slab = default("oak_slab");
        assert_eq!(property_value(state_for_placement(slab, 2, 0.8, 0.0), "type"), Some("top"));
        assert_eq!(property_value(state_for_placement(slab, 2, 0.2, 0.0), "type"), Some("bottom"));
    }

    #[test]
    fn default_state_is_kept_for_other_properties() {
        let furnace = default("furnace");
        // The lit property is not set by placement, so it keeps the default value.
        assert_eq!(property_value(state_for_placement(furnace, 2, 0.5, 0.0), "lit"), property_value(furnace, "lit"));
    }

    #[test]
    fn beds_place_a_foot_and_a_head_in_their_facing() {
        let bed = default("red_bed");
        // yaw 90 looks west, so the bed faces west and the head goes one block west.
        let foot = state_for_placement(bed, 1, 0.5, 90.0);
        assert_eq!(property_value(foot, "part"), Some("foot"));
        assert_eq!(property_value(foot, "facing"), Some("west"));
        let (offset, head) = second_half(foot).unwrap();
        assert_eq!(offset, (-1, 0, 0));
        assert_eq!(property_value(head, "part"), Some("head"));
        assert_eq!(property_value(head, "facing"), Some("west"));
        // Breaking the head finds the foot one step east, and the reverse holds too.
        assert_eq!(partner_offset(head), Some((1, 0, 0)));
        assert_eq!(partner_offset(foot), Some((-1, 0, 0)));
        assert!(same_block(foot, head));
        assert!(!same_block(foot, default("oak_door")));
    }

    #[test]
    fn hinge_goes_on_the_side_the_player_clicked() {
        let door = default("oak_door");
        // Facing north: the left side is west, so a click on the west half hinges left.
        let facing_north = state_for_placement(door, 3, 0.5, 180.0);
        assert_eq!(property_value(door_hinge(facing_north, 0.2, 0.5, 0, 0), "hinge"), Some("left"));
        assert_eq!(property_value(door_hinge(facing_north, 0.8, 0.5, 0, 0), "hinge"), Some("right"));
        // Facing east: the left side is north, so a click on the north half hinges left.
        let facing_east = state_for_placement(door, 3, 0.5, 270.0);
        assert_eq!(property_value(door_hinge(facing_east, 0.5, 0.2, 0, 0), "hinge"), Some("left"));
        assert_eq!(property_value(door_hinge(facing_east, 0.5, 0.8, 0, 0), "hinge"), Some("right"));
        // Full blocks beside the door win over the cursor.
        assert_eq!(property_value(door_hinge(facing_north, 0.8, 0.5, 2, 0), "hinge"), Some("left"));
        assert_eq!(property_value(door_hinge(facing_north, 0.2, 0.5, 0, 1), "hinge"), Some("right"));
        // The upper half keeps the hinge.
        let (_, upper) = second_half(door_hinge(facing_north, 0.2, 0.5, 0, 0)).unwrap();
        assert_eq!(property_value(upper, "hinge"), Some("left"));
    }

    /// Sets a trapdoor's half, for tests.
    #[cfg(test)]
    fn encode_half(state: u16, half: &str) -> u16 {
        let entry = entry_for_state(state).unwrap();
        let mut indices = decode(entry, state);
        let (i, p) = entry.properties.iter().enumerate().find(|(_, p)| p.name == "half").unwrap();
        indices[i] = p.values.iter().position(|v| *v == half).unwrap() as u16;
        encode(entry, &indices)
    }

    #[test]
    fn trapdoors_collide_only_as_closed_plates() {
        let closed_bottom = with_bool(default("oak_trapdoor"), "open", false);
        let bottom = {
            let mut s = closed_bottom;
            s = encode_half(s, "bottom");
            s
        };
        assert_eq!(collision_y(bottom), Some((0.0, 3.0 / 16.0)));
        let top = encode_half(closed_bottom, "top");
        assert_eq!(collision_y(top), Some((13.0 / 16.0, 1.0)));
        // An open trapdoor is a thin wall, still full height.
        assert_eq!(collision_y(with_bool(top, "open", true)), Some((0.0, 1.0)));
        assert_eq!(collision_y(default("stone")), Some((0.0, 1.0)));
    }

    #[test]
    fn levers_attach_to_the_clicked_face() {
        let lever = default("lever");
        let floor = state_for_placement(lever, 1, 0.5, 0.0);
        assert_eq!(property_value(floor, "face"), Some("floor"));
        assert_eq!(property_value(floor, "facing"), Some("south")); // looking south
        let wall = state_for_placement(lever, 2, 0.5, 0.0);
        assert_eq!(property_value(wall, "face"), Some("wall"));
        assert_eq!(property_value(wall, "facing"), Some("north")); // points away from the north face
        let ceiling = state_for_placement(lever, 0, 0.5, 0.0);
        assert_eq!(property_value(ceiling, "face"), Some("ceiling"));
    }

    #[test]
    fn levers_and_trapdoors_toggle_on_click() {
        let lever = default("lever");
        let on = toggled(lever).unwrap();
        assert_eq!(bool_property(on, "powered"), Some(true));
        assert_eq!(bool_property(toggled(on).unwrap(), "powered"), Some(false));
        let trapdoor = with_bool(default("oak_trapdoor"), "open", false);
        assert_eq!(bool_property(toggled(trapdoor).unwrap(), "open"), Some(true));
        assert_eq!(toggled(default("stone")), None);
    }

    #[test]
    fn every_bed_places_and_breaks_as_a_pair() {
        let colors = [
            "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
            "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black",
        ];
        let looks = [(90.0, "west"), (270.0, "east"), (0.0, "south"), (180.0, "north")];
        for color in colors {
            let name = format!("{color}_bed");
            let bed = default(&name);
            for (yaw, facing) in looks {
                let foot = state_for_placement(bed, 1, 0.5, yaw);
                assert_eq!(property_value(foot, "part"), Some("foot"), "{name}");
                assert_eq!(property_value(foot, "facing"), Some(facing), "{name}");
                let (offset, head) = second_half(foot).unwrap_or_else(|| panic!("{name} has no head"));
                assert_eq!(property_value(head, "part"), Some("head"), "{name}");
                assert_eq!(property_value(head, "facing"), Some(facing), "{name}");
                // The head sits one block from the foot, in the facing direction.
                assert_eq!(offset, facing_offset(facing), "{name}");
                // Breaking either half finds the other, and points back to it.
                assert_eq!(partner_offset(foot), Some(offset), "{name}");
                assert_eq!(partner_offset(head), Some(negate(offset)), "{name}");
                assert!(same_block(foot, head), "{name}");
            }
        }
    }

    #[test]
    fn block_rules_for_the_new_placements() {
        // Anvil: the look direction, turned clockwise (looking north gives east).
        let anvil = state_for_placement(default("anvil"), 1, 0.5, 180.0);
        assert_eq!(property_value(anvil, "facing"), Some("east"));
        // Grindstone: clicking the top sits it on the block; clicking a side attaches it.
        let grind = default("grindstone");
        assert_eq!(property_value(state_for_placement(grind, 1, 0.5, 0.0), "face"), Some("floor"));
        assert_eq!(property_value(state_for_placement(grind, 2, 0.5, 0.0), "face"), Some("wall"));
        // Hopper: into the block it's placed against, or down from the top or bottom.
        let hopper = default("hopper");
        assert_eq!(property_value(state_for_placement(hopper, 2, 0.5, 0.0), "facing"), Some("south"));
        assert_eq!(property_value(state_for_placement(hopper, 1, 0.5, 0.0), "facing"), Some("down"));
        assert_eq!(property_value(state_for_placement(hopper, 0, 0.5, 0.0), "facing"), Some("down"));
        // Dispenser: faces the player, up when they look down, down when they look up.
        let disp = default("dispenser");
        assert_eq!(property_value(state_for_placement_at(disp, 1, 0.5, 0.0, 80.0), "facing"), Some("up"));
        assert_eq!(property_value(state_for_placement_at(disp, 1, 0.5, 0.0, -80.0), "facing"), Some("down"));
        assert_eq!(property_value(state_for_placement_at(disp, 1, 0.5, 0.0, 0.0), "facing"), Some("north"));
        // Shulker box: opens out from the side that was clicked.
        let shulker = default("shulker_box");
        assert_eq!(property_value(state_for_placement(shulker, 1, 0.5, 0.0), "facing"), Some("up"));
        assert_eq!(property_value(state_for_placement(shulker, 4, 0.5, 0.0), "facing"), Some("west"));
    }

    #[test]
    fn toggling_a_door_flips_its_open_state() {
        let door = default("oak_door");
        let closed = with_bool(door, "open", false);
        assert_eq!(bool_property(closed, "open"), Some(false));
        assert_eq!(bool_property(with_bool(closed, "open", true), "open"), Some(true));
    }

    #[test]
    fn collision_heights_come_from_the_shape_data() {
        // A pressure plate has no collision box, so a player can stand in it.
        assert_eq!(collision_y(default("stone_pressure_plate")), None);
        // A carpet's box is 1/16 of a block tall.
        assert_eq!(collision_y(default("white_carpet")), Some((0.0, 1.0 / 16.0)));
        assert_eq!(collision_y(default("stone")), Some((0.0, 1.0)));
        assert_eq!(collision_y(sanctum::AIR), None);
    }

    #[test]
    fn a_slab_entering_the_same_slab_makes_a_double_slab() {
        let bottom = with_property(default("oak_slab"), "type", "bottom").unwrap();
        let top = with_property(default("oak_slab"), "type", "top").unwrap();
        let double = with_property(default("oak_slab"), "type", "double").unwrap();
        // Entering a bottom slab's top face (face 1), or a top slab's bottom face (face 0).
        assert_eq!(double_slab(bottom, bottom, 1, 0.5), Some(double));
        assert_eq!(double_slab(top, bottom, 0, 0.5), Some(double));
        // Either half of the same slab doubles it on the open face.
        assert_eq!(double_slab(bottom, top, 1, 0.5), Some(double));
        // From the side, only in the open half: upper half for a bottom slab, lower for a top one.
        assert_eq!(double_slab(bottom, bottom, 2, 0.75), Some(double));
        assert_eq!(double_slab(bottom, bottom, 2, 0.25), None);
        assert_eq!(double_slab(top, bottom, 4, 0.25), Some(double));
        // Other faces, other slabs, and other blocks don't double.
        assert_eq!(double_slab(bottom, bottom, 0, 0.5), None);
        assert_eq!(double_slab(bottom, default("stone_slab"), 1, 0.5), None);
        assert_eq!(double_slab(bottom, default("stone"), 1, 0.5), None);
    }

    #[test]
    fn door_sides_follow_the_facing() {
        let door = default("oak_door");
        let north = state_for_placement(door, 3, 0.5, 180.0);
        assert_eq!(door_sides(north), Some(((-1, 0, 0), (1, 0, 0))));
        assert!(is_full(default("stone")));
        assert!(!is_full(default("oak_door")));
    }

    #[test]
    fn doors_place_a_lower_and_an_upper_half() {
        let door = default("oak_door");
        let lower = state_for_placement(door, 2, 0.5, 0.0);
        assert_eq!(property_value(lower, "half"), Some("lower"));
        let ((dx, dy, dz), upper) = second_half(lower).unwrap();
        assert_eq!((dx, dy, dz), (0, 1, 0));
        assert_eq!(property_value(upper, "half"), Some("upper"));
        // The upper half keeps the lower half's facing and hinge.
        assert_eq!(property_value(upper, "facing"), property_value(lower, "facing"));
        assert_eq!(property_value(upper, "hinge"), property_value(lower, "hinge"));
        assert_eq!(partner_offset(upper), Some((0, -1, 0)));
        assert_eq!(partner_offset(lower), Some((0, 1, 0)));
        assert_eq!(second_half(default("oak_stairs")), None);
    }

    #[test]
    fn placing_as_the_default_gives_the_default_state() {
        let stairs = default("oak_stairs");
        // yaw 180 looks north, and a bottom-half side click keeps the default half.
        assert_eq!(state_for_placement(stairs, 2, 0.2, 180.0), stairs);
    }
}
