//! Players in the world and their inventories, shared by every connection.
//!
//! The server owns each player's inventory: all 46 slots and the cursor item.
//! The client's changes are recorded here. Changes the server makes itself
//! (a swap, a drop, wearing armour) are returned to the caller, which sends
//! them to the client, so both sides keep the same items.

use crate::armor;
use sanctum::{BlockPos, Chunk, ChunkPos, World};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Mutex;
use tokio::sync::broadcast;

pub type Uuid = [u8; 16];

/// Game mode for new players: creative, as on the rest of the server.
pub const DEFAULT_GAMEMODE: u8 = 1;

/// Empty Slot encoding: item count 0.
pub const EMPTY_SLOT: &[u8] = &[0];

/// Player inventory (window 0) slots, numbered as the client numbers them.
pub const INVENTORY_SLOTS: usize = 46;
pub const HEAD_SLOT: usize = 5;
pub const CHEST_SLOT: usize = 6;
pub const LEGS_SLOT: usize = 7;
pub const FEET_SLOT: usize = 8;
pub const HOTBAR_FIRST_SLOT: usize = 36;
pub const HOTBAR_SIZE: usize = 9;
pub const OFF_HAND_SLOT: usize = 45;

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

#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub entity_id: i32,
    pub uuid: Uuid,
    pub name: String,
    pub pose: Pose,
    /// Selected hotbar slot, 0 to 8.
    pub held: usize,
    /// All inventory slots, as raw Slot bytes.
    pub inventory: Vec<Vec<u8>>,
    /// The item on the cursor.
    pub cursor: Vec<u8>,
    /// The state ID the client last sent, echoed in packets the server sends.
    pub state_id: i32,
    /// Game mode: 0 survival, 1 creative, 2 adventure, 3 spectator.
    pub gamemode: u8,
}

impl Player {
    pub fn main_hand(&self) -> &[u8] {
        &self.inventory[HOTBAR_FIRST_SLOT + self.held]
    }

    pub fn off_hand(&self) -> &[u8] {
        &self.inventory[OFF_HAND_SLOT]
    }
}

#[derive(Clone, Debug)]
pub enum Event {
    Joined(Player),
    Moved(Player),
    Equipped(Player),
    /// A player swung an arm: `off_hand` is true for the off hand.
    Swung { entity_id: i32, off_hand: bool },
    /// A block changed to a new state. Everyone in the world sees it.
    BlockChanged { pos: BlockPos, state: u16 },
    /// A chat line for everyone.
    Chat(String),
    /// A player's game mode changed.
    GameMode { entity_id: i32, uuid: Uuid, mode: u8 },
    /// A player's operator level changed, so their command tree must be resent.
    Permissions(String),
    Left(Player),
}

/// What a session gets when it joins.
pub struct Session {
    pub me: Player,
    /// Players already in the world, not including `me`.
    pub others: Vec<Player>,
    pub events: broadcast::Receiver<Event>,
}

/// A slot number and its new contents.
pub type SlotChange = (usize, Vec<u8>);

pub struct Roster {
    players: Mutex<BTreeMap<i32, Player>>,
    /// Whether `--debugutils` was given. Enables the debug command.
    debug_utils: bool,
    /// Operator levels by player name. Players without an entry are level 0.
    privileges: Mutex<BTreeMap<String, u8>>,
    world: Mutex<World>,
    next_id: AtomicI32,
    events: broadcast::Sender<Event>,
}

impl Roster {
    /// A roster with the given operator levels already set.
    pub fn new(ops: &[(String, u8)]) -> Self {
        let (events, _) = broadcast::channel(256);
        let privileges = ops.iter().filter(|(_, l)| *l > 0).cloned().collect();
        Self {
            players: Mutex::new(BTreeMap::new()),
            privileges: Mutex::new(privileges),
            debug_utils: false,
            world: Mutex::new(World::blank("world")),
            next_id: AtomicI32::new(1),
            events,
        }
    }

    fn players(&self) -> std::sync::MutexGuard<'_, BTreeMap<i32, Player>> {
        self.players.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Turns debug utilities on or off. Set once, before the server starts.
    pub fn set_debug_utils(&mut self, on: bool) {
        self.debug_utils = on;
    }

    /// Whether debug utilities are on.
    pub fn debug_utils(&self) -> bool {
        self.debug_utils
    }

    /// The operator level of a player, by name. Zero if they have none.
    pub fn level(&self, name: &str) -> u8 {
        self.privileges.lock().unwrap_or_else(|e| e.into_inner()).get(name).copied().unwrap_or(0)
    }

    /// Sets a player's operator level. Level 0 removes the entry.
    pub fn set_level(&self, name: &str, level: u8) {
        let mut privileges = self.privileges.lock().unwrap_or_else(|e| e.into_inner());
        if level == 0 {
            privileges.remove(name);
        } else {
            privileges.insert(name.to_string(), level);
        }
        let _ = self.events.send(Event::Permissions(name.to_string()));
    }

    /// Sets a player's game mode, matched by name without regard to case.
    /// Returns `false` if nobody by that name is online.
    pub fn set_gamemode(&self, name: &str, mode: u8) -> bool {
        let mut players = self.players();
        let Some(p) = players.values_mut().find(|p| p.name.eq_ignore_ascii_case(name)) else {
            return false;
        };
        p.gamemode = mode;
        let _ = self.events.send(Event::GameMode { entity_id: p.entity_id, uuid: p.uuid, mode });
        true
    }

    /// The name of an online player as the server has it, matched without
    /// regard to case. `None` if nobody by that name is online.
    pub fn online_name(&self, name: &str) -> Option<String> {
        self.players()
            .values()
            .find(|p| p.name.eq_ignore_ascii_case(name))
            .map(|p| p.name.clone())
    }

    /// Names of the players online, sorted.
    pub fn player_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.players().values().map(|p| p.name.clone()).collect();
        names.sort();
        names
    }

    /// Sends a chat line to every session.
    pub fn broadcast(&self, text: String) {
        let _ = self.events.send(Event::Chat(text));
    }

    fn world(&self) -> std::sync::MutexGuard<'_, World> {
        self.world.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Where players spawn.
    pub fn spawn(&self) -> BlockPos {
        self.world().spawn
    }

    /// A copy of a chunk, for sending to a joining client.
    pub fn chunk(&self, pos: ChunkPos) -> Chunk {
        self.world().chunk(pos)
    }

    /// The block a player stands in, by name. `None` if they're not online.
    pub fn player_block_pos(&self, name: &str) -> Option<BlockPos> {
        self.players().values().find(|p| p.name == name).map(|p| BlockPos::new(
            p.pose.x.floor() as i32,
            p.pose.y.floor() as i32,
            p.pose.z.floor() as i32,
        ))
    }

    /// The state ID at a position.
    #[cfg(test)]
    pub fn block(&self, pos: BlockPos) -> u16 {
        self.world().block(pos)
    }

    /// Sets a block and tells every session. Returns `false` if `pos` is
    /// outside the world.
    pub fn set_block(&self, pos: BlockPos, state: u16) -> bool {
        let mut world = self.world();
        let Some(old) = world.set_block(pos, state) else { return false };
        if old != state {
            let _ = self.events.send(Event::BlockChanged { pos, state });
        }
        true
    }

    /// A copy of the item in a player's main or off hand.
    pub fn item_in_hand(&self, entity_id: i32, off_hand: bool) -> Option<Vec<u8>> {
        self.players().get(&entity_id).map(|p| {
            if off_hand { p.off_hand().to_vec() } else { p.main_hand().to_vec() }
        })
    }

    /// Adds a player with an empty inventory. The receiver is subscribed before
    /// the snapshot is taken, so no join or move is missed in between.
    pub fn join(&self, name: &str, uuid: Uuid, pose: Pose) -> Session {
        let mut players = self.players();
        let events = self.events.subscribe();
        let me = Player {
            entity_id: self.next_id.fetch_add(1, Ordering::Relaxed),
            uuid,
            name: name.to_string(),
            pose,
            held: 0,
            inventory: vec![EMPTY_SLOT.to_vec(); INVENTORY_SLOTS],
            cursor: EMPTY_SLOT.to_vec(),
            state_id: 0,
            gamemode: DEFAULT_GAMEMODE,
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

    pub fn state_id(&self, entity_id: i32) -> i32 {
        self.players().get(&entity_id).map_or(0, |p| p.state_id)
    }

    /// Applies changes the client reported: a window click, or a creative slot.
    /// Out-of-range slots are ignored.
    pub fn apply_client(&self, entity_id: i32, changes: Vec<SlotChange>, cursor: Option<Vec<u8>>, state_id: Option<i32>) {
        let mut players = self.players();
        let Some(p) = players.get_mut(&entity_id) else { return };
        let mut equipment_changed = false;
        for (slot, item) in changes {
            if slot < INVENTORY_SLOTS {
                equipment_changed |= is_equipment_slot(slot);
                p.inventory[slot] = item;
            }
        }
        if let Some(cursor) = cursor {
            p.cursor = cursor;
        }
        if let Some(state_id) = state_id {
            p.state_id = state_id;
        }
        if equipment_changed {
            let _ = self.events.send(Event::Equipped(p.clone()));
        }
    }

    pub fn set_held(&self, entity_id: i32, slot: usize) {
        let mut players = self.players();
        if let Some(p) = players.get_mut(&entity_id) {
            p.held = slot;
            let _ = self.events.send(Event::Equipped(p.clone()));
        }
    }

    /// The F key: swaps the held item with the off hand. Returns the changed slots.
    pub fn swap_hands(&self, entity_id: i32) -> Vec<SlotChange> {
        let mut players = self.players();
        let Some(p) = players.get_mut(&entity_id) else { return Vec::new() };
        let main = HOTBAR_FIRST_SLOT + p.held;
        p.inventory.swap(main, OFF_HAND_SLOT);
        let _ = self.events.send(Event::Equipped(p.clone()));
        vec![(main, p.inventory[main].clone()), (OFF_HAND_SLOT, p.inventory[OFF_HAND_SLOT].clone())]
    }

    /// Drops from the held slot: one item, or the whole stack. Returns the changed slot.
    pub fn drop_held(&self, entity_id: i32, whole_stack: bool) -> Vec<SlotChange> {
        let mut players = self.players();
        let Some(p) = players.get_mut(&entity_id) else { return Vec::new() };
        let main = HOTBAR_FIRST_SLOT + p.held;
        p.inventory[main] = after_drop(&p.inventory[main], whole_stack);
        let _ = self.events.send(Event::Equipped(p.clone()));
        vec![(main, p.inventory[main].clone())]
    }

    /// Right-click armour: wears a copy of the held item if its slot is empty.
    /// Players are in creative mode, where the item stays in the hand. Returns
    /// the changed slot, if any.
    pub fn wear_from_hand(&self, entity_id: i32) -> Vec<SlotChange> {
        let mut players = self.players();
        let Some(p) = players.get_mut(&entity_id) else { return Vec::new() };
        let main = HOTBAR_FIRST_SLOT + p.held;
        let Some(slot) = slot_item_id(&p.inventory[main]).and_then(armor::armor_slot_for_item) else {
            return Vec::new();
        };
        if p.inventory[slot] != EMPTY_SLOT {
            return Vec::new();
        }
        p.inventory[slot] = p.inventory[main].clone();
        let _ = self.events.send(Event::Equipped(p.clone()));
        vec![(slot, p.inventory[slot].clone())]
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

/// Whether a slot shows in another player's view: the hotbar, off hand, or armour.
pub fn is_equipment_slot(slot: usize) -> bool {
    slot == OFF_HAND_SLOT || (HEAD_SLOT..=FEET_SLOT).contains(&slot) || (HOTBAR_FIRST_SLOT..HOTBAR_FIRST_SLOT + HOTBAR_SIZE).contains(&slot)
}

/// The item ID at the start of a raw Slot, or `None` for an empty slot.
pub fn slot_item_id(slot: &[u8]) -> Option<i32> {
    let mut rd = incantation::Reader::new(slot);
    if rd.varint().ok()? == 0 {
        return None;
    }
    rd.varint().ok()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_item_id_reads_the_first_item() {
        assert_eq!(slot_item_id(&[0x01, 0x03, 0x00, 0x00]), Some(3));
        assert_eq!(slot_item_id(EMPTY_SLOT), None);
    }

    #[test]
    fn dropping_one_item_keeps_the_rest_of_the_stack() {
        let stack = [0x03, 0x01, 0x00, 0x00];
        assert_eq!(after_drop(&stack, false), vec![0x02, 0x01, 0x00, 0x00]);
        assert_eq!(after_drop(&stack, true), vec![0x00]);
        assert_eq!(after_drop(&[0x01, 0x01, 0x00, 0x00], false), vec![0x00]);
    }

    #[test]
    fn equipment_slots_are_hotbar_offhand_and_armour() {
        assert!(is_equipment_slot(36));
        assert!(is_equipment_slot(45));
        assert!(is_equipment_slot(5));
        assert!(!is_equipment_slot(9)); // crafting
        assert!(!is_equipment_slot(20)); // main inventory
    }
}
