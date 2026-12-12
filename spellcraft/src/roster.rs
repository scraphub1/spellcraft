//! Players currently in the world, shared by every connection.
//!
//! Each play session joins here, gets an entity ID, and receives events for
//! other players joining, moving, and leaving. Events go out on a broadcast
//! channel; a session skips the events about itself.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Mutex;
use tokio::sync::broadcast;

pub type Uuid = [u8; 16];

/// Where a player is and which way they face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f32,
    pub pitch: f32,
    pub on_ground: bool,
}

/// Hotbar slots, and an empty slot's encoding (item count 0).
pub const HOTBAR_SIZE: usize = 9;
pub const EMPTY_SLOT: &[u8] = &[0];

#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub entity_id: i32,
    pub uuid: Uuid,
    pub name: String,
    pub pose: Pose,
    /// Selected hotbar slot, 0 to 8.
    pub held: usize,
    /// Raw Slot encoding of each hotbar slot, as the client sent it.
    pub hotbar: Vec<Vec<u8>>,
    /// Off hand, feet, legs, chest, head, in that order (see `WORN_SLOTS`).
    pub worn: Vec<Vec<u8>>,
}

/// Equipment IDs for `worn`, after main hand (0): off hand, feet, legs,
/// chest, head.
pub const WORN_SLOTS: usize = 5;
pub const WORN_OFF_HAND: usize = 0;
pub const WORN_FEET: usize = 1;
pub const WORN_LEGS: usize = 2;
pub const WORN_CHEST: usize = 3;
pub const WORN_HEAD: usize = 4;

/// The item ID at the start of a raw Slot, or `None` for an empty slot.
pub fn slot_item_id(slot: &[u8]) -> Option<i32> {
    let mut rd = incantation::Reader::new(slot);
    if rd.varint().ok()? == 0 {
        return None;
    }
    rd.varint().ok()
}

/// Index into `worn` for a creative inventory slot, or `None` if the slot
/// isn't armor or the off hand. Slot 45 is the off hand; 5 to 8 are head,
/// chest, legs, and feet.
pub fn worn_index(creative_slot: i16) -> Option<usize> {
    match creative_slot {
        45 => Some(0),
        8 => Some(1),
        7 => Some(2),
        6 => Some(3),
        5 => Some(4),
        _ => None,
    }
}

/// The Slot left after dropping one item, or the whole stack. The item count
/// is the first VarInt of a Slot, so the rest of the encoding is kept as is.
pub fn after_drop(slot: &[u8], whole_stack: bool) -> Vec<u8> {
    let mut rd = incantation::Reader::new(slot);
    let Ok(count) = rd.varint() else {
        return EMPTY_SLOT.to_vec();
    };
    if whole_stack || count <= 1 {
        return EMPTY_SLOT.to_vec();
    }
    let mut out = incantation::Writer::new();
    out.varint(count - 1);
    out.bytes(&slot[rd.position()..]);
    out.into_bytes()
}

impl Player {
    /// The item in the player's hand, as a raw Slot encoding.
    pub fn main_hand(&self) -> &[u8] {
        &self.hotbar[self.held]
    }
}

#[derive(Clone, Debug)]
pub enum Event {
    Joined(Player),
    Moved(Player),
    Equipped(Player),
    /// A player swung an arm: `off_hand` is true for the off hand.
    Swung { entity_id: i32, off_hand: bool },
    Left(Player),
}

/// What a session gets when it joins.
pub struct Session {
    pub me: Player,
    /// Players already in the world, not including `me`.
    pub others: Vec<Player>,
    pub events: broadcast::Receiver<Event>,
}

pub struct Roster {
    players: Mutex<BTreeMap<i32, Player>>,
    next_id: AtomicI32,
    events: broadcast::Sender<Event>,
}

impl Roster {
    pub fn new() -> Self {
        let (events, _) = broadcast::channel(256);
        Self {
            players: Mutex::new(BTreeMap::new()),
            next_id: AtomicI32::new(1),
            events,
        }
    }

    fn players(&self) -> std::sync::MutexGuard<'_, BTreeMap<i32, Player>> {
        self.players.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Adds a player. The receiver is subscribed before the snapshot is
    /// taken, so no join or move is missed in between.
    pub fn join(&self, name: &str, uuid: Uuid, pose: Pose) -> Session {
        let mut players = self.players();
        let events = self.events.subscribe();
        let me = Player {
            entity_id: self.next_id.fetch_add(1, Ordering::Relaxed),
            uuid,
            name: name.to_string(),
            pose,
            held: 0,
            hotbar: vec![EMPTY_SLOT.to_vec(); HOTBAR_SIZE],
            worn: vec![EMPTY_SLOT.to_vec(); WORN_SLOTS],
        };
        let others = players.values().cloned().collect();
        players.insert(me.entity_id, me.clone());
        let _ = self.events.send(Event::Joined(me.clone()));
        Session { me, others, events }
    }

    pub fn moved(&self, entity_id: i32, pose: Pose) {
        let mut players = self.players();
        if let Some(p) = players.get_mut(&entity_id) {
            p.pose = pose;
            let _ = self.events.send(Event::Moved(p.clone()));
        }
    }

    pub fn set_held(&self, entity_id: i32, slot: usize) {
        let mut players = self.players();
        if let Some(p) = players.get_mut(&entity_id) {
            p.held = slot;
            let _ = self.events.send(Event::Equipped(p.clone()));
        }
    }

    pub fn set_worn(&self, entity_id: i32, index: usize, item: Vec<u8>) {
        let mut players = self.players();
        if let Some(p) = players.get_mut(&entity_id) {
            p.worn[index] = item;
            let _ = self.events.send(Event::Equipped(p.clone()));
        }
    }

    pub fn set_hotbar(&self, entity_id: i32, index: usize, item: Vec<u8>) {
        let mut players = self.players();
        if let Some(p) = players.get_mut(&entity_id) {
            p.hotbar[index] = item;
            let _ = self.events.send(Event::Equipped(p.clone()));
        }
    }

    /// Drops from the held slot: one item, or the whole stack.
    pub fn drop_held(&self, entity_id: i32, whole_stack: bool) {
        let mut players = self.players();
        if let Some(p) = players.get_mut(&entity_id) {
            let held = p.held;
            p.hotbar[held] = after_drop(&p.hotbar[held], whole_stack);
            let _ = self.events.send(Event::Equipped(p.clone()));
        }
    }

    /// The F key: swaps the held item with the off hand. Returns the held
    /// slot index and both items afterwards, so the client can be updated.
    pub fn swap_hands(&self, entity_id: i32) -> Option<(usize, Vec<u8>, Vec<u8>)> {
        let mut players = self.players();
        let p = players.get_mut(&entity_id)?;
        let held = p.held;
        std::mem::swap(&mut p.hotbar[held], &mut p.worn[WORN_OFF_HAND]);
        let _ = self.events.send(Event::Equipped(p.clone()));
        Some((held, p.hotbar[held].clone(), p.worn[WORN_OFF_HAND].clone()))
    }

    /// Right-click armor: wears a copy of the held item if its slot is empty.
    /// Players are in creative mode, where the item stays in the inventory.
    pub fn wear_from_hand(&self, entity_id: i32) {
        let mut players = self.players();
        let Some(p) = players.get_mut(&entity_id) else { return };
        let held = p.held;
        let Some(index) = slot_item_id(&p.hotbar[held]).and_then(crate::armor::worn_slot_for_item) else { return };
        if p.worn[index] != EMPTY_SLOT {
            return;
        }
        p.worn[index] = p.hotbar[held].clone();
        let _ = self.events.send(Event::Equipped(p.clone()));
    }

    pub fn swing(&self, entity_id: i32, off_hand: bool) {
        let _ = self.events.send(Event::Swung { entity_id, off_hand });
    }

    pub fn leave(&self, entity_id: i32) {
        let mut players = self.players();
        if let Some(p) = players.remove(&entity_id) {
            let _ = self.events.send(Event::Left(p));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_item_id_reads_the_first_item() {
        assert_eq!(slot_item_id(&[0x01, 0x03, 0x00, 0x00]), Some(3));
        assert_eq!(slot_item_id(EMPTY_SLOT), None);
    }

    #[test]
    fn armor_maps_to_its_worn_slot() {
        assert_eq!(crate::armor::worn_slot_for_item(856), Some(WORN_HEAD));
        assert_eq!(crate::armor::worn_slot_for_item(857), Some(WORN_CHEST));
        assert_eq!(crate::armor::worn_slot_for_item(773), Some(WORN_CHEST)); // elytra
        assert_eq!(crate::armor::worn_slot_for_item(1), None); // not armor
    }
}
