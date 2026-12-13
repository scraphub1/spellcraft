//! Players in the world and their inventories, shared by every connection.
//!
//! The server owns each player's inventory: all 46 slots and the cursor item.
//! The client's changes are recorded here. Changes the server makes itself
//! (a swap, a drop, wearing armour) are returned to the caller, which sends
//! them to the client, so both sides keep the same items.

use crate::armor;
use crate::items::ITEM_STACKS;
use incantation::Writer;
use std::time::{Duration, Instant};
use sanctum::{BlockPos, Chunk, ChunkPos, World};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Mutex;
use tokio::sync::broadcast;

pub type Uuid = [u8; 16];

/// Ticks per second the server aims for, before `/debug tps goal` changes it.
pub const DEFAULT_TICK_GOAL: f64 = 20.0;

/// How often the debug give tool moves on to the next step.
#[derive(Clone, Copy, Debug)]
pub enum GivePace {
    /// Once per game tick.
    Tick,
    /// At a fixed interval.
    Every(Duration),
}

/// How many of each item the debug give tool gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GiveAmount {
    Count(i32),
    /// The stack size of each item.
    Stack,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GiveStage {
    Give,
    Delete,
}

/// The debug give tool: gives each item to a player in one empty slot, then
/// removes it, in item ID order.
#[derive(Debug)]
struct GiveJob {
    entity_id: i32,
    slot: usize,
    pace: GivePace,
    amount: GiveAmount,
    index: usize,
    stage: GiveStage,
    next_at: Instant,
}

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
    /// The server's ticks per second, measured once a second (debug utilities).
    Tps(f64),
    /// One inventory slot of a player changed, for the debug give tool.
    SetSlot { entity_id: i32, slot: usize, item: Vec<u8> },
    /// A message for one player only.
    Whisper { entity_id: i32, text: String },
    /// A player's game mode changed from `previous` to the player's current mode.
    GameMode { player: Player, previous: u8 },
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

/// Game mode number for spectator.
const SPECTATOR_MODE: u8 = 3;

pub struct Roster {
    players: Mutex<BTreeMap<i32, Player>>,
    /// The debug give tool, while it runs.
    give_job: Mutex<Option<GiveJob>>,
    /// Entity IDs of players who see the TPS banner (debug utilities).
    tps_viewers: Mutex<BTreeSet<i32>>,
    /// The tick goal (ticks per second) and whether the server keeps to it (fixed).
    tick_settings: Mutex<(f64, bool)>,
    /// Whether `--debugutils` was given. Enables the debug command.
    debug_utils: bool,
    /// Whether blocks are refused where a player stands. On unless toggled off by the debug command.
    place_blocked_by_players: AtomicBool,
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
            tps_viewers: Mutex::new(BTreeSet::new()),
            give_job: Mutex::new(None),
            tick_settings: Mutex::new((DEFAULT_TICK_GOAL, false)),
            world: Mutex::new(World::blank("world")),
            next_id: AtomicI32::new(1),
            place_blocked_by_players: AtomicBool::new(true),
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

    /// The game mode of an online player, by entity ID. Defaults to creative.
    /// The player's look direction, in degrees.
    pub fn yaw_of(&self, entity_id: i32) -> f32 {
        self.players().get(&entity_id).map_or(0.0, |p| p.pose.yaw)
    }

    pub fn gamemode_of(&self, entity_id: i32) -> u8 {
        self.players().get(&entity_id).map_or(DEFAULT_GAMEMODE, |p| p.gamemode)
    }

    /// A copy of every online player.
    pub fn players_snapshot(&self) -> Vec<Player> {
        self.players().values().cloned().collect()
    }

    /// The entity ID of an online player, matched without regard to case.
    pub fn entity_id_of(&self, name: &str) -> Option<i32> {
        self.players().values().find(|p| p.name.eq_ignore_ascii_case(name)).map(|p| p.entity_id)
    }

    /// The tick goal, and whether the server keeps to it.
    pub fn tick_settings(&self) -> (f64, bool) {
        *self.tick_settings.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Sets the tick goal. The caller checks the range.
    pub fn set_tick_goal(&self, goal: f64) {
        self.tick_settings.lock().unwrap_or_else(|e| e.into_inner()).0 = goal;
    }

    /// Turns fixed ticks on or off. Returns whether they are now on.
    pub fn toggle_fixed_ticks(&self) -> bool {
        let mut s = self.tick_settings.lock().unwrap_or_else(|e| e.into_inner());
        s.1 = !s.1;
        s.1
    }

    /// Turns the TPS banner on or off for a player. Returns whether it is now on.
    pub fn toggle_tps(&self, entity_id: i32) -> bool {
        let mut viewers = self.tps_viewers.lock().unwrap_or_else(|e| e.into_inner());
        if viewers.remove(&entity_id) {
            false
        } else {
            viewers.insert(entity_id);
            true
        }
    }

    /// Whether a player sees the TPS banner.
    pub fn tps_on(&self, entity_id: i32) -> bool {
        self.tps_viewers.lock().unwrap_or_else(|e| e.into_inner()).contains(&entity_id)
    }

    /// Sends a TPS measurement to every session.
    pub fn publish_tps(&self, tps: f64) {
        let _ = self.events.send(Event::Tps(tps));
    }

    /// Whether debug utilities are on.
    pub fn debug_utils(&self) -> bool {
        self.debug_utils
    }

    /// Toggles whether blocks may be placed where a player stands. Returns whether
    /// placing there is now allowed.
    pub fn toggle_placing_on_players(&self) -> bool {
        let blocked = !self.place_blocked_by_players.load(Ordering::Relaxed);
        self.place_blocked_by_players.store(blocked, Ordering::Relaxed);
        blocked
    }

    /// Whether a block with state `state` at `pos` would overlap a player who
    /// isn't a spectator. Players are 0.6 wide and 1.8 tall, measured from their feet.
    pub fn blocked_by_player(&self, pos: BlockPos, state: u16) -> bool {
        if !self.place_blocked_by_players.load(Ordering::Relaxed)
            || !crate::placement::collides(state)
            || crate::placement::is_door(state)
        {
            return false;
        }
        let Some((y_min, y_max)) = crate::placement::collision_y(state) else {
            return false;
        };
        const HALF_WIDTH: f64 = 0.3;
        const HEIGHT: f64 = 1.8;
        let (bx, by, bz) = (pos.x as f64, pos.y as f64, pos.z as f64);
        self.players().values().any(|p| {
            p.gamemode != SPECTATOR_MODE
                && p.pose.x - HALF_WIDTH < bx + 1.0
                && p.pose.x + HALF_WIDTH > bx
                && p.pose.y < by + y_max
                && p.pose.y + HEIGHT > by + y_min
                && p.pose.z - HALF_WIDTH < bz + 1.0
                && p.pose.z + HALF_WIDTH > bz
        })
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
        let previous = p.gamemode;
        p.gamemode = mode;
        let _ = self.events.send(Event::GameMode { player: p.clone(), previous });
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

    /// Starts the debug give tool for a player. Fails if one is already running,
    /// or if the player's inventory has no empty slot to use.
    pub fn start_give_all(&self, entity_id: i32, pace: GivePace, amount: GiveAmount) -> Result<(), String> {
        let mut job = self.give_job.lock().unwrap_or_else(|e| e.into_inner());
        if job.is_some() {
            return Err("A giveall is already running.".to_string());
        }
        let players = self.players();
        let Some(p) = players.get(&entity_id) else {
            return Err("You are not online.".to_string());
        };
                // Hotbar first, so the item lands where the player can use it at once.
        let Some(slot) = (36..=44).chain(9..=35).find(|&i| p.inventory[i] == EMPTY_SLOT) else {
            return Err("Your inventory has no empty slot. Clear one first.".to_string());
        };
        *job = Some(GiveJob {
            entity_id,
            slot,
            pace,
            amount,
            index: 0,
            stage: GiveStage::Give,
            next_at: Instant::now(),
        });
        Ok(())
    }

    /// Runs one step of the debug give tool if it is due: give the current
    /// item, or remove it. Called once per game tick.
    pub fn give_step(&self, now: Instant) {
        let mut guard = self.give_job.lock().unwrap_or_else(|e| e.into_inner());
        let Some(mut job) = guard.take() else { return };
        if let GivePace::Every(interval) = job.pace {
            if now < job.next_at {
                *guard = Some(job);
                return;
            }
            job.next_at = now + interval;
        }
        let mut players = self.players();
        let Some(p) = players.get_mut(&job.entity_id) else {
            // The player left; the job ends.
            return;
        };
        let (entity_id, slot) = (job.entity_id, job.slot);
        match job.stage {
            GiveStage::Give => {
                let (id, stack) = ITEM_STACKS[job.index];
                let count = match job.amount {
                    GiveAmount::Count(n) => n,
                    GiveAmount::Stack => stack as i32,
                };
                let item = encode_item(count, id);
                p.inventory[slot] = item.clone();
                let _ = self.events.send(Event::SetSlot { entity_id, slot, item });
                job.stage = GiveStage::Delete;
            }
            GiveStage::Delete => {
                p.inventory[slot] = EMPTY_SLOT.to_vec();
                let _ = self.events.send(Event::SetSlot { entity_id, slot, item: EMPTY_SLOT.to_vec() });
                job.stage = GiveStage::Give;
                job.index += 1;
                if job.index >= ITEM_STACKS.len() {
                    let _ = self.events.send(Event::Whisper {
                        entity_id,
                        text: format!("giveall finished: {} items.", ITEM_STACKS.len()),
                    });
                    return;
                }
            }
        }
        *guard = Some(job);
    }

    /// Whether the debug give tool is running.
    #[cfg(test)]
    pub fn give_job_running(&self) -> bool {
        self.give_job.lock().unwrap_or_else(|e| e.into_inner()).is_some()
    }

    /// Uses one item from a hand, for placing a block. Returns the slot that changed.
    pub fn consume_in_hand(&self, entity_id: i32, off_hand: bool) -> Vec<SlotChange> {
        let mut players = self.players();
        let Some(p) = players.get_mut(&entity_id) else { return Vec::new() };
        let index = if off_hand { OFF_HAND_SLOT } else { HOTBAR_FIRST_SLOT + p.held };
        p.inventory[index] = after_drop(&p.inventory[index], false);
        let _ = self.events.send(Event::Equipped(p.clone()));
        vec![(index, p.inventory[index].clone())]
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
        self.tps_viewers.lock().unwrap_or_else(|e| e.into_inner()).remove(&entity_id);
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
    fn placing_uses_one_item_from_the_hand() {
        let r = Roster::new(&[]);
        let session = r.join("Steve", [7; 16], Pose { x: 0.0, y: 64.0, z: 0.0, yaw: 0.0, pitch: 0.0, on_ground: true });
        let id = session.me.entity_id;
        let stack = vec![0x03, 0x01, 0x00, 0x00];
        r.apply_client(id, vec![(HOTBAR_FIRST_SLOT, stack)], None, None);
        let changes = r.consume_in_hand(id, false);
        assert_eq!(changes, vec![(HOTBAR_FIRST_SLOT, vec![0x02, 0x01, 0x00, 0x00])]);
    }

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

/// A raw Slot holding `count` of item `id`, with no components.
fn encode_item(count: i32, id: i32) -> Vec<u8> {
    let mut w = Writer::new();
    w.varint(count);
    w.varint(id);
    w.varint(0); // components added
    w.varint(0); // components removed
    w.into_bytes()
}

#[cfg(test)]
mod placement_tests {
    use super::*;

    fn pose(x: f64, y: f64, z: f64) -> Pose {
        Pose { x, y, z, yaw: 0.0, pitch: 0.0, on_ground: true }
    }

    #[test]
    fn players_block_placement_where_they_stand() {
        let r = Roster::new(&[]);
        r.join("Steve", [2; 16], pose(0.5, 64.0, 0.5));
        let stone = crate::blocks::default_state("stone").unwrap();
        // The block the player stands in, and the one above their head.
        assert!(r.blocked_by_player(BlockPos::new(0, 64, 0), stone));
        assert!(r.blocked_by_player(BlockPos::new(0, 65, 0), stone));
        // A block next to the player is fine.
        assert!(!r.blocked_by_player(BlockPos::new(1, 64, 0), stone));
        // Doors can be placed on players.
        let door = crate::blocks::default_state("oak_door").unwrap();
        assert!(!r.blocked_by_player(BlockPos::new(0, 64, 0), door));
        // A closed trapdoor at feet height is a plate that the player stands in.
        let trapdoor = crate::blocks::default_state("oak_trapdoor").unwrap();
        assert!(r.blocked_by_player(BlockPos::new(0, 64, 0), trapdoor));
        // An open trapdoor doesn't collide.
        let open = crate::placement::with_bool(trapdoor, "open", true);
        assert!(!r.blocked_by_player(BlockPos::new(0, 64, 0), open));
        // Blocks without a collision box don't stop placement.
        let flower = crate::blocks::default_state("dandelion").unwrap();
        assert!(!r.blocked_by_player(BlockPos::new(0, 64, 0), flower));
    }

    #[test]
    fn spectators_do_not_block_placement() {
        let r = Roster::new(&[]);
        r.join("Steve", [2; 16], pose(0.5, 64.0, 0.5));
        r.set_gamemode("Steve", SPECTATOR_MODE);
        let stone = crate::blocks::default_state("stone").unwrap();
        assert!(!r.blocked_by_player(BlockPos::new(0, 64, 0), stone));
    }

    #[test]
    fn the_toggle_turns_the_check_off_and_on() {
        let r = Roster::new(&[]);
        r.join("Steve", [2; 16], pose(0.5, 64.0, 0.5));
        let stone = crate::blocks::default_state("stone").unwrap();
        assert!(!r.toggle_placing_on_players()); // now allowed
        assert!(!r.blocked_by_player(BlockPos::new(0, 64, 0), stone));
        assert!(r.toggle_placing_on_players()); // blocked again
        assert!(r.blocked_by_player(BlockPos::new(0, 64, 0), stone));
    }
}
