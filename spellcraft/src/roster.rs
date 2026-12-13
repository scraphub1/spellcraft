//! Players in the world and their inventories, shared by every connection.
//!
//! The server owns each player's inventory: all 46 slots and the cursor item.
//! The client's changes are recorded here. Changes the server makes itself
//! (a swap, a drop, wearing armour) are returned to the caller, which sends
//! them to the client, so both sides keep the same items.

use crate::armor;
use crate::placement;
use crate::items::ITEM_STACKS;
use incantation::Writer;
use std::time::{Duration, Instant};
use sanctum::{BlockPos, Chunk, ChunkPos, World};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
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
    /// Entity flags shown to others: 0x02 sneaking, 0x08 sprinting.
    pub flags: u8,
    /// The open crafting table, if any: slot 0 is the result, slots 1 to 9 the grid.
    pub crafting: Option<Vec<Vec<u8>>>,
}

/// Entity flag bits, as the client reads them from metadata.
pub const FLAG_SNEAKING: u8 = 0x02;
pub const FLAG_SPRINTING: u8 = 0x08;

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
    /// Many blocks changed at once, such as from `/debug block area`. Sent in
    /// per-section packets, so a large batch doesn't flood the event queue.
    BlocksChanged { changes: Arc<Vec<(BlockPos, u16)>> },
    /// A block changed to a new state. Everyone in the world sees it.
    BlockChanged { pos: BlockPos, state: u16 },
    /// A chat line for everyone.
    Chat(String),
    /// The server's ticks per second, measured once a second (debug utilities).
    Tps(f64),
    /// A new usage sample is ready. Sessions show it to players who asked.
    StatsTick,
    /// One inventory slot of a player changed, for the debug give tool.
    SetSlot { entity_id: i32, slot: usize, item: Vec<u8> },
    /// A message for one player only.
    Whisper { entity_id: i32, text: String },
    /// A player's game mode changed from `previous` to the player's current mode.
    GameMode { player: Player, previous: u8 },
    /// A block's crack stage changed (0 to 9), or cleared (-1). Everyone sees it.
    BreakStage { entity_id: i32, pos: BlockPos, stage: i8 },
    /// Progress of a dig in progress. Everyone except the digger sees it: the
    /// digger's client animates its own dig.
    /// An explosion's sound and particles, for everyone. Its blocks come as block changes.
    Explosion { center: BlockPos, power: f64 },
    /// A world event, such as a block break's particles and sound, for everyone.
    /// `except` is the entity that should not hear it: a digger whose own client already played it.
    WorldEvent { effect: i32, pos: BlockPos, data: i32, except: i32 },
    /// A block has taken enough damage from its diggers. Each session breaks it.
    BreakDue { pos: BlockPos, digger: i32 },
    /// A player mined a block. `value` is their total of that block, for the statistics screen.
    Mined { entity_id: i32, block: i32, value: i32 },
    /// A player's entity flags changed (sneaking, sprinting). Others see the new flags.
    Posture { entity_id: i32, flags: u8 },
    /// A player's operator level changed, so their command tree must be resent.
    Permissions(String),
    Left(Player),
    /// Asks one player's client to open a debug window of the given UI code.
    DebugWindow { entity_id: i32, code: i32 },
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

/// A survival dig in progress. Each tick it adds damage to its block, and the
/// block breaks once the damage from all its diggers reaches 10.
#[derive(Clone, Copy, Debug)]
pub struct Dig {
    pub pos: BlockPos,
    /// Ticks to break the block from undamaged, with one digger.
    pub full_ticks: f64,
}

/// Rays cast from an explosion's centre, spread evenly over a sphere.
const RAYS: usize = 400;
/// Strength a ray loses for each block of air it crosses, and for each solid block it breaks through.
const AIR_DROP: f64 = 0.5;
const BLOCK_DROP: f64 = 0.5;
/// How far a ray moves each step, in blocks.
const RAY_STEP: f64 = 0.3;

/// A random number in [0, 1) from a seed and an index, using a splitmix hash.
fn unit_random(seed: u64, index: u64) -> f64 {
    let mut z = seed.wrapping_add(index.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// Nanoseconds since the epoch, for seeding explosions.
fn nanos_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64)
}

/// Unit directions spread evenly over a sphere, using a Fibonacci spiral.
fn fibonacci_directions(n: usize) -> Vec<[f64; 3]> {
    let golden = std::f64::consts::PI * (3.0 - 5f64.sqrt());
    (0..n)
        .map(|i| {
            let y = 1.0 - 2.0 * (i as f64 + 0.5) / n as f64;
            let r = (1.0 - y * y).max(0.0).sqrt();
            let theta = golden * i as f64;
            [theta.cos() * r, y, theta.sin() * r]
        })
        .collect()
}

/// Cracks on a block: its stage (0 to 10), when that was set, and how many
/// ticks it takes to heal one level.
#[derive(Clone, Copy, Debug)]
pub struct BlockDamage {
    pub stage: f64,
    pub updated: Instant,
    pub ticks_per_level: f64,
    /// The stage last shown to everyone, as a whole number 0 to 9.
    pub sent: i8,
}

impl BlockDamage {
    /// The stage now, with healing applied.
    fn healed(&self) -> f64 {
        let healed = self.updated.elapsed().as_secs_f64() * 20.0 / self.ticks_per_level;
        (self.stage - healed).max(0.0)
    }
}

/// Breaking cracks on blocks have 10 levels, shown as stages 0 to 9.
const MAX_CRACK: f64 = 9.99;

pub struct Roster {
    /// Digs in progress, by player.
    digs: Mutex<BTreeMap<i32, Dig>>,
    /// Cracks on blocks, by position. Blocks heal over time, so the stage is worked out when read.
    damage: Mutex<BTreeMap<(i32, i32, i32), BlockDamage>>,
    /// The crack animation ID each block uses. Each block has its own, so the
    /// client shows every cracked block at once. IDs are negative, so they never
    /// clash with player entity IDs.
    crack_ids: Mutex<BTreeMap<(i32, i32, i32), i32>>,
    /// Blocks mined by each player, by name, as block type ID to count.
    mined: Mutex<BTreeMap<String, BTreeMap<i32, i32>>>,
    /// Counts explosions, so each one gets a different seed.
    next_blast: AtomicU64,
    /// Samples server usage each second, and the latest sample.
    stats_sampler: Mutex<crate::stats::Sampler>,
    stats_now: Mutex<crate::stats::Snapshot>,
    /// Which usage stats each player has on, by entity ID.
    stat_viewers: Mutex<BTreeMap<i32, BTreeSet<String>>>,
    next_crack: AtomicI32,
    /// Crafting recipes, from the world folder or the defaults.
    recipes: Vec<crate::recipes::Recipe>,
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
        // Large enough that a session falling briefly behind during a big change loses nothing.
        let (events, _) = broadcast::channel(65536);
        let privileges = ops.iter().filter(|(_, l)| *l > 0).cloned().collect();
        Self {
            digs: Mutex::new(BTreeMap::new()),
            damage: Mutex::new(BTreeMap::new()),
            crack_ids: Mutex::new(BTreeMap::new()),
            mined: Mutex::new(BTreeMap::new()),
            next_blast: AtomicU64::new(1),
            stats_sampler: Mutex::new(crate::stats::Sampler::new()),
            stats_now: Mutex::new(crate::stats::Snapshot::default()),
            stat_viewers: Mutex::new(BTreeMap::new()),
            next_crack: AtomicI32::new(-1),
            recipes: crate::recipes::load(),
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
    /// Counts a block a player mined and tells that player the new total.
    pub fn record_mined(&self, entity_id: i32, block: i32) {
        let name = match self.players().get(&entity_id) {
            Some(p) => p.name.clone(),
            None => return,
        };
        let value = {
            let mut mined = self.mined.lock().unwrap_or_else(|e| e.into_inner());
            let counts = mined.entry(name).or_default();
            let count = counts.entry(block).or_insert(0);
            *count += 1;
            *count
        };
        let _ = self.events.send(Event::Mined { entity_id, block, value });
    }

    /// Every block a player has mined, with the counts, for their statistics on join.
    pub fn mined_counts(&self, name: &str) -> Vec<(i32, i32)> {
        let mined = self.mined.lock().unwrap_or_else(|e| e.into_inner());
        mined.get(name).map_or_else(Vec::new, |c| c.iter().map(|(&b, &n)| (b, n)).collect())
    }

    /// Plays a world event at a block for everyone.
    pub fn world_event(&self, effect: i32, pos: BlockPos, data: i32, except: i32) {
        let _ = self.events.send(Event::WorldEvent { effect, pos, data, except });
    }

    /// Asks one player's client to open a window of the given UI code.
    pub fn open_debug_window(&self, entity_id: i32, code: i32) {
        let _ = self.events.send(Event::DebugWindow { entity_id, code });
    }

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
    /// Samples server usage and tells every session to show it to those who asked.
    pub fn publish_stats(&self) {
        let snap = self.stats_sampler.lock().unwrap_or_else(|e| e.into_inner()).sample();
        *self.stats_now.lock().unwrap_or_else(|e| e.into_inner()) = snap;
        let _ = self.events.send(Event::StatsTick);
    }

    pub fn stats_now(&self) -> crate::stats::Snapshot {
        *self.stats_now.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Turns a usage stat on or off for a player. Returns whether it is now on.
    pub fn toggle_stat(&self, entity_id: i32, name: &str) -> bool {
        let mut viewers = self.stat_viewers.lock().unwrap_or_else(|e| e.into_inner());
        let chosen = viewers.entry(entity_id).or_default();
        if chosen.remove(name) {
            false
        } else {
            chosen.insert(name.to_string());
            true
        }
    }

    /// The usage stats a player has on.
    pub fn stats_viewing(&self, entity_id: i32) -> Vec<String> {
        let viewers = self.stat_viewers.lock().unwrap_or_else(|e| e.into_inner());
        viewers.get(&entity_id).map_or_else(Vec::new, |c| c.iter().cloned().collect())
    }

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

    pub fn world(&self) -> std::sync::MutexGuard<'_, World> {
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

    /// Breaks a block that is not air, and tells everyone. Returns the state it
    /// had, or `None` if it was already air or outside the world. Every session
    /// sees a break, but only the first to call this gets the state, so the
    /// break's sound and effects happen once.
    pub fn take_block(&self, pos: BlockPos) -> Option<u16> {
        let mut world = self.world();
        if !world.in_bounds(pos) || world.block(pos) == sanctum::AIR {
            return None;
        }
        let old = world.set_block(pos, sanctum::AIR)?;
        drop(world);
        let _ = self.events.send(Event::BlockChanged { pos, state: sanctum::AIR });
        Some(old)
    }

    /// Sets many blocks at once, then tells everyone in one event. Returns how
    /// many were inside the world.
    pub fn set_blocks(&self, changes: Vec<(BlockPos, u16)>) -> usize {
        let mut world = self.world();
        let mut inside = 0;
        let mut applied = Vec::new();
        for (pos, state) in changes {
            if let Some(old) = world.set_block(pos, state) {
                inside += 1;
                if old != state {
                    applied.push((pos, state));
                }
            }
        }
        drop(world);
        if !applied.is_empty() {
            let _ = self.events.send(Event::BlocksChanged { changes: Arc::new(applied) });
        }
        inside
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
            flags: 0,
            crafting: None,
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

    /// Sets or clears one entity flag for a player, and tells everyone if it changed.
    pub fn set_flag(&self, entity_id: i32, bit: u8, on: bool) {
        let mut players = self.players();
        if let Some(p) = players.get_mut(&entity_id) {
            let flags = if on { p.flags | bit } else { p.flags & !bit };
            if flags != p.flags {
                p.flags = flags;
                let _ = self.events.send(Event::Posture { entity_id, flags });
            }
        }
    }

    #[cfg(test)]
    pub fn flags_of(&self, entity_id: i32) -> u8 {
        self.players().get(&entity_id).map_or(0, |p| p.flags)
    }

    /// The crack animation ID for a block, made on first use.
    fn crack_id(&self, pos: BlockPos) -> i32 {
        let mut ids = self.crack_ids.lock().unwrap_or_else(|e| e.into_inner());
        *ids.entry((pos.x, pos.y, pos.z)).or_insert_with(|| self.next_crack.fetch_sub(1, Ordering::Relaxed))
    }

    /// Forgets a block's crack animation once its cracks are gone.
    fn forget_crack_id(&self, key: (i32, i32, i32)) {
        self.crack_ids.lock().unwrap_or_else(|e| e.into_inner()).remove(&key);
    }

    /// Starts or replaces a player's survival dig.
    pub fn start_dig(&self, entity_id: i32, pos: BlockPos, full_ticks: f64) {
        // Cracks heal until a dig starts, then only grow. Apply the healing so far now,
        // so the dig starts from the stage the block has healed to.
        let key = (pos.x, pos.y, pos.z);
        let healed = self.damage_stage(pos);
        {
            let mut damage = self.damage.lock().unwrap_or_else(|e| e.into_inner());
            match damage.get_mut(&key) {
                Some(d) if healed > 0.0 => {
                    d.stage = healed;
                    d.updated = Instant::now();
                }
                _ => {
                    damage.remove(&key);
                }
            }
        }
        self.digs.lock().unwrap_or_else(|e| e.into_inner()).insert(entity_id, Dig { pos, full_ticks });
    }

    /// Whether the player is still digging this block.
    pub fn dig_active(&self, entity_id: i32, pos: BlockPos) -> bool {
        self.digs.lock().unwrap_or_else(|e| e.into_inner()).get(&entity_id).is_some_and(|d| d.pos == pos)
    }

    /// Stops a player's dig. The damage it added stays on the block and heals.
    pub fn cancel_dig(&self, entity_id: i32) {
        self.digs.lock().unwrap_or_else(|e| e.into_inner()).remove(&entity_id);
    }

    /// The crack stage of a block now, with healing applied.
    pub fn damage_stage(&self, pos: BlockPos) -> f64 {
        let damage = self.damage.lock().unwrap_or_else(|e| e.into_inner());
        damage.get(&(pos.x, pos.y, pos.z)).map_or(0.0, |d| d.healed())
    }

    /// Sets a block's crack stage. A stage of zero clears the cracks.
    pub fn set_damage(&self, _entity_id: i32, pos: BlockPos, stage: f64, ticks_per_level: f64) {
        let key = (pos.x, pos.y, pos.z);
        let mut damage = self.damage.lock().unwrap_or_else(|e| e.into_inner());
        if stage <= 0.0 {
            if let Some(old) = damage.remove(&key) {
                if old.sent >= 0 {
                    let crack = self.crack_id(pos);
                    let _ = self.events.send(Event::BreakStage { entity_id: crack, pos, stage: -1 });
                }
                self.forget_crack_id(key);
            }
            return;
        }
        let stage = stage.min(MAX_CRACK);
        let shown = stage.floor() as i8;
        damage.insert(key, BlockDamage { stage, updated: Instant::now(), ticks_per_level, sent: shown });
        let crack = self.crack_id(pos);
        let _ = self.events.send(Event::BreakStage { entity_id: crack, pos, stage: shown });
    }

    /// Run once per server tick. Each dig adds damage to its block, and blocks
    /// with no digger heal. Sends the crack stage whenever it changes, and asks
    /// every session to break a block once its damage reaches 10.
    pub fn crack_step(&self) {
        let now = Instant::now();
        let mut events = Vec::new();
        let mut per_block: BTreeMap<(i32, i32, i32), f64> = BTreeMap::new();
        {
            let digs = self.digs.lock().unwrap_or_else(|e| e.into_inner());
            for dig in digs.values() {
                let key = (dig.pos.x, dig.pos.y, dig.pos.z);
                *per_block.entry(key).or_insert(0.0) += 10.0 / dig.full_ticks.max(1.0);
            }
        }

        // Blocks with diggers gain damage. Their healing stops while they are dug.
        let mut broken = Vec::new();
        for (&key, &gain) in &per_block {
            let pos = BlockPos::new(key.0, key.1, key.2);
            // Use the stored stage, not the healed one: a block being dug doesn't heal.
            let current = self.damage.lock().unwrap_or_else(|e| e.into_inner()).get(&key).map_or(0.0, |d| d.stage);
            let stage = (current + gain).min(10.0);
            let crack = self.crack_id(pos);
            let mut damage = self.damage.lock().unwrap_or_else(|e| e.into_inner());
            let per_level = damage.get(&key).map_or_else(
                || crate::breaking::ticks_per_level(placement::block_name(self.block(pos)).unwrap_or("")).unwrap_or(1.0),
                |d| d.ticks_per_level,
            );
            let sent = damage.get(&key).map_or(-1, |d| d.sent);
            let shown = stage.floor() as i8;
            damage.insert(key, BlockDamage { stage, updated: now, ticks_per_level: per_level, sent: shown });
            drop(damage);
            if stage >= 10.0 {
                broken.push((key, pos, crack));
            } else if shown != sent {
                events.push(Event::BreakStage { entity_id: crack, pos, stage: shown });
            }
        }
        for (key, pos, crack) in broken {
            let mut digs = self.digs.lock().unwrap_or_else(|e| e.into_inner());
            let digger = digs.iter().find(|(_, d)| d.pos == pos).map_or(0, |(id, _)| *id);
            digs.retain(|_, d| d.pos != pos);
            drop(digs);
            self.damage.lock().unwrap_or_else(|e| e.into_inner()).remove(&key);
            self.forget_crack_id(key);
            events.push(Event::BreakStage { entity_id: crack, pos, stage: -1 });
            events.push(Event::BreakDue { pos, digger });
        }

        // Blocks nobody is digging heal.
        {
            let mut damage = self.damage.lock().unwrap_or_else(|e| e.into_inner());
            let mut healed_away = Vec::new();
            for (&key, d) in damage.iter_mut() {
                if per_block.contains_key(&key) {
                    continue;
                }
                let pos = BlockPos::new(key.0, key.1, key.2);
                let now_stage = d.healed();
                let crack = self.crack_id(pos);
                if now_stage <= 0.0 {
                    if d.sent >= 0 {
                        events.push(Event::BreakStage { entity_id: crack, pos, stage: -1 });
                    }
                    healed_away.push(key);
                    continue;
                }
                let stage = now_stage.floor().clamp(0.0, 9.0) as i8;
                if stage != d.sent {
                    d.sent = stage;
                    events.push(Event::BreakStage { entity_id: crack, pos, stage });
                    // Resend the block's state too, so the client redraws the cracked block.
                    events.push(Event::BlockChanged { pos, state: self.world().block(pos) });
                }
            }
            for key in healed_away {
                damage.remove(&key);
                self.forget_crack_id(key);
            }
        }
        for event in events {
            let _ = self.events.send(event);
        }
    }

    /// An explosion at `center`. Blocks whose resistance is below the blast
    /// strength break. Others crack in proportion to how hard they were hit.
    /// Returns how many blocks broke and how many cracked.
    pub fn explode(&self, center: BlockPos, power: f64) -> (usize, usize) {
        // The centre is 50% stronger than the power. Rays spread out from it,
        // losing strength to air and to the resistance of each block they reach.
        let base = power * 1.5;
        // Each explosion gets its own seed, so no two blasts scatter alike.
        let seed = self.next_blast.fetch_add(1, Ordering::Relaxed) ^ nanos_now();
        // The strongest ray that reaches each solid block, by position.
        let mut reached: BTreeMap<(i32, i32, i32), f64> = BTreeMap::new();
        for (i, dir) in fibonacci_directions(RAYS).into_iter().enumerate() {
            // Each ray is 70% to 130% of the base strength, so the blast is uneven.
            let mut intensity = base * (0.7 + 0.6 * unit_random(seed, i as u64));
            let mut at = [center.x as f64 + 0.5, center.y as f64 + 0.5, center.z as f64 + 0.5];
            let mut last: Option<(i32, i32, i32)> = None;
            while intensity > 0.0 {
                let cell = (at[0].floor() as i32, at[1].floor() as i32, at[2].floor() as i32);
                if last != Some(cell) {
                    last = Some(cell);
                    let state = self.block(BlockPos::new(cell.0, cell.1, cell.2));
                    match placement::block_name(state).and_then(crate::breaking::hardness) {
                        // Air, and anything without a hardness, costs a little strength per block.
                        None => intensity -= AIR_DROP,
                        Some(_) if state == sanctum::AIR => intensity -= AIR_DROP,
                        // Unbreakable: stops the ray.
                        Some(h) if h < 0.0 => intensity = 0.0,
                        Some(h) => {
                            let resistance = h as f64 * 3.0;
                            let entry = reached.entry(cell).or_insert(0.0);
                            *entry = entry.max(intensity);
                            // Strong enough to get through (and break), or it stops here.
                            intensity = if intensity >= resistance { intensity - resistance - BLOCK_DROP } else { 0.0 };
                        }
                    }
                }
                at[0] += dir[0] * RAY_STEP;
                at[1] += dir[1] * RAY_STEP;
                at[2] += dir[2] * RAY_STEP;
            }
        }

        // Apply the damage once every ray has been cast, so the rays all see the same world.
        let (mut broken, mut cracked) = (0, 0);
        for (cell, intensity) in reached {
            let pos = BlockPos::new(cell.0, cell.1, cell.2);
            let state = self.block(pos);
            let Some(resistance) = placement::block_name(state)
                .and_then(crate::breaking::hardness)
                .map(|h| h as f64 * 3.0)
            else {
                continue;
            };
            if intensity >= resistance {
                if self.set_block(pos, sanctum::AIR) {
                    self.set_damage(0, pos, 0.0, 1.0);
                    broken += 1;
                }
            } else {
                // Cracks add up with what the block already has. Full cracks break it.
                let stage = self.damage_stage(pos) + intensity / resistance * 10.0;
                if stage >= MAX_CRACK {
                    if self.set_block(pos, sanctum::AIR) {
                        self.set_damage(0, pos, 0.0, 1.0);
                        broken += 1;
                    }
                } else {
                    let per_level = crate::breaking::hardness(placement::block_name(state).unwrap_or("")).unwrap_or(1.0) as f64 * 10.0;
                    self.set_damage(0, pos, stage, per_level);
                    cracked += 1;
                }
            }
        }
        let _ = self.events.send(Event::Explosion { center, power });
        (broken, cracked)
    }

    /// Opens a crafting table for a player. Returns `false` if one is already open.
    pub fn open_crafting(&self, entity_id: i32) -> bool {
        let mut players = self.players();
        match players.get_mut(&entity_id) {
            Some(p) if p.crafting.is_none() => {
                p.crafting = Some(vec![EMPTY_SLOT.to_vec(); 10]);
                true
            }
            _ => false,
        }
    }

    pub fn crafting_open(&self, entity_id: i32) -> bool {
        self.players().get(&entity_id).is_some_and(|p| p.crafting.is_some())
    }

    /// The crafting window as the client sees it: 46 slots, the state ID, and
    /// the cursor. Slots 0 to 9 are the table, and 10 to 45 are the player's inventory.
    pub fn crafting_window(&self, entity_id: i32) -> Option<(Vec<Vec<u8>>, i32, Vec<u8>)> {
        let players = self.players();
        let p = players.get(&entity_id)?;
        let table = p.crafting.as_ref()?;
        let slots = (0..INVENTORY_SLOTS)
            .map(|w| if w <= 9 { table[w].clone() } else { p.inventory[w - 1].clone() })
            .collect();
        Some((slots, p.state_id, p.cursor.clone()))
    }

    /// Applies a click in the crafting window. Taking the result uses one of each
    /// ingredient. The result is then worked out again from the grid.
    pub fn apply_crafting(&self, entity_id: i32, changes: Vec<SlotChange>, cursor: Vec<u8>, state_id: i32) {
        let mut players = self.players();
        let Some(p) = players.get_mut(&entity_id) else { return };
        let Some(table) = p.crafting.as_mut() else { return };
        let had_result = slot_count(&table[0]) > 0;
        let mut took_result = false;
        for (window_slot, item) in changes {
            if window_slot == 0 {
                took_result |= had_result && slot_count(&item) == 0;
            } else if window_slot <= 9 {
                table[window_slot] = item;
            } else if window_slot < INVENTORY_SLOTS + 1 {
                p.inventory[window_slot - 1] = item;
            }
        }
        if took_result {
            for cell in table.iter_mut().skip(1) {
                let n = slot_count(cell);
                if n > 0 {
                    *cell = with_count(cell, n - 1);
                }
            }
        }
        let grid = grid_ids(table);
        table[0] = match crate::recipes::craft(&self.recipes, &grid) {
            Some((item, count)) => make_slot(item, count as i32),
            None => EMPTY_SLOT.to_vec(),
        };
        p.cursor = cursor;
        p.state_id = state_id;
    }

    /// Closes the crafting table. Its grid items go back to the player's
    /// inventory, into the first empty slot. Returns the changed inventory slots.
    pub fn close_crafting(&self, entity_id: i32) -> Vec<SlotChange> {
        let mut players = self.players();
        let Some(p) = players.get_mut(&entity_id) else { return Vec::new() };
        let Some(table) = p.crafting.take() else { return Vec::new() };
        let mut changes = Vec::new();
        for item in table.into_iter().skip(1) {
            if slot_count(&item) == 0 {
                continue;
            }
            if let Some(slot) = (9..INVENTORY_SLOTS).find(|&i| slot_count(&p.inventory[i]) == 0) {
                p.inventory[slot] = item.clone();
                changes.push((slot, item));
            }
        }
        changes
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
/// The number of items in a Slot.
fn slot_count(slot: &[u8]) -> i32 {
    incantation::Reader::new(slot).varint().unwrap_or(0)
}

/// A Slot holding `count` of the same item and components as `slot`.
fn with_count(slot: &[u8], count: i32) -> Vec<u8> {
    if count <= 0 {
        return EMPTY_SLOT.to_vec();
    }
    let mut rd = incantation::Reader::new(slot);
    let _ = rd.varint();
    let mut out = incantation::Writer::new();
    out.varint(count);
    out.bytes(&slot[rd.position()..]);
    out.into_bytes()
}

/// A new Slot with no components, for a recipe result.
fn make_slot(item: i32, count: i32) -> Vec<u8> {
    if count <= 0 {
        return EMPTY_SLOT.to_vec();
    }
    let mut out = incantation::Writer::new();
    out.varint(count);
    out.varint(item);
    out.varint(0); // components added
    out.varint(0); // components removed
    out.into_bytes()
}

/// The item IDs of the 3x3 grid, row-major, with 0 for an empty cell.
fn grid_ids(table: &[Vec<u8>]) -> [i32; 9] {
    let mut grid = [0; 9];
    for (i, cell) in grid.iter_mut().enumerate() {
        if slot_count(&table[i + 1]) > 0 {
            *cell = slot_item_id(&table[i + 1]).unwrap_or(0);
        }
    }
    grid
}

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
    fn a_block_can_only_be_taken_once() {
        let r = Roster::new(&[]);
        let pos = BlockPos::new(0, 64, 0);
        let stone = crate::blocks::default_state("stone").unwrap();
        r.set_block(pos, stone);
        assert_eq!(r.take_block(pos), Some(stone));
        assert_eq!(r.take_block(pos), None);
        assert_eq!(r.block(pos), sanctum::AIR);
    }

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

    fn item_id(name: &str) -> i32 {
        crate::item_names::ITEM_IDS.iter().find(|(n, _)| *n == name).unwrap().1
    }

    #[test]
    fn crafting_shows_the_result_and_uses_ingredients_when_taken() {
        let r = Roster::new(&[]);
        r.join("Steve", [2; 16], pose(0.5, 64.0, 0.5));
        let id = r.players().keys().copied().next().unwrap();
        assert!(r.open_crafting(id));
        assert!(!r.open_crafting(id)); // already open

        // Put a log in the top-left grid cell.
        let log = make_slot(item_id("minecraft:oak_log"), 1);
        r.apply_crafting(id, vec![(1, log)], EMPTY_SLOT.to_vec(), 1);
        let (slots, _, _) = r.crafting_window(id).unwrap();
        assert_eq!(slot_count(&slots[0]), 4); // four planks
        assert_eq!(slot_item_id(&slots[0]), Some(item_id("minecraft:oak_planks")));

        // Taking the result uses the log up.
        r.apply_crafting(id, vec![(0, EMPTY_SLOT.to_vec())], make_slot(item_id("minecraft:oak_planks"), 4), 2);
        let (slots, _, _) = r.crafting_window(id).unwrap();
        assert_eq!(slot_count(&slots[1]), 0);
        assert_eq!(slot_count(&slots[0]), 0);
    }

    #[test]
    fn closing_crafting_returns_grid_items_to_the_inventory() {
        let r = Roster::new(&[]);
        r.join("Steve", [2; 16], pose(0.5, 64.0, 0.5));
        let id = r.players().keys().copied().next().unwrap();
        r.open_crafting(id);
        r.apply_crafting(id, vec![(5, make_slot(item_id("minecraft:stone"), 3))], EMPTY_SLOT.to_vec(), 1);
        let changes = r.close_crafting(id);
        assert_eq!(changes.len(), 1);
        assert_eq!(slot_count(&changes[0].1), 3);
        assert!(!r.crafting_open(id));
    }

    #[test]
    fn explosions_break_weak_blocks_and_crack_strong_ones() {
        let r = Roster::new(&[]);
        let stone = crate::blocks::default_state("stone").unwrap();
        let air = sanctum::AIR;
        // Stone at the centre of a small explosion: cracked, not broken.
        r.set_block(BlockPos::new(0, 64, 0), stone);
        let (broken, cracked) = r.explode(BlockPos::new(0, 64, 0), 1.0);
        assert!(cracked >= 1);
        assert_eq!(r.block(BlockPos::new(0, 64, 0)), stone);
        assert!(r.damage_stage(BlockPos::new(0, 64, 0)) > 0.0);
        // A dirt block in a strong blast is broken.
        let dirt = crate::blocks::default_state("dirt").unwrap();
        r.set_block(BlockPos::new(3, 64, 0), dirt);
        let (broken2, _) = r.explode(BlockPos::new(0, 64, 0), 8.0);
        assert!(broken + broken2 >= 1);
        assert_eq!(r.block(BlockPos::new(3, 64, 0)), air);
    }

    #[test]
    fn mining_counts_per_block_and_reports_the_total() {
        let r = Roster::new(&[]);
        let session = r.join("Steve", [2; 16], pose(0.5, 64.0, 0.5));
        let mut events = session.events;
        let id = session.me.entity_id;
        r.record_mined(id, 1);
        r.record_mined(id, 1);
        let totals: Vec<i32> = std::iter::from_fn(|| events.try_recv().ok())
            .filter_map(|e| match e {
                Event::Mined { entity_id, block: 1, value } if entity_id == id => Some(value),
                _ => None,
            })
            .collect();
        assert_eq!(totals, vec![1, 2]);
        assert_eq!(r.mined_counts("Steve"), vec![(1, 2)]);
    }

    #[test]
    fn a_dig_starts_from_the_stage_the_block_healed_to() {
        let r = Roster::new(&[]);
        let pos = BlockPos::new(0, 64, 0);
        r.set_damage(0, pos, 5.0, 1.0); // 20 levels a second
        std::thread::sleep(std::time::Duration::from_millis(150));
        r.start_dig(7, pos, 100.0);
        r.crack_step();
        assert!(r.damage_stage(pos) < 3.5, "healed to about 2, not back to 5: {}", r.damage_stage(pos));
    }

    #[test]
    fn a_big_area_is_one_batched_event() {
        let r = Roster::new(&[]);
        let session = r.join("Steve", [2; 16], pose(0.5, 64.0, 0.5));
        let mut events = session.events;
        let stone = crate::blocks::default_state("stone").unwrap();
        let changes: Vec<(BlockPos, u16)> = (0..32 * 32 * 32)
            .map(|i| (BlockPos::new(i % 32, 64 + (i / 1024) % 32, (i / 32) % 32), stone))
            .collect();
        assert_eq!(r.set_blocks(changes), 32 * 32 * 32);
        let batches: Vec<usize> = std::iter::from_fn(|| events.try_recv().ok())
            .filter_map(|e| match e {
                Event::BlocksChanged { changes } => Some(changes.len()),
                _ => None,
            })
            .collect();
        assert_eq!(batches, vec![32 * 32 * 32]);
    }

    #[test]
    fn ray_strength_varies_within_thirty_percent() {
        let values: Vec<f64> = (0..RAYS as u64).map(|i| unit_random(42, i)).collect();
        assert!(values.iter().all(|&v| (0.0..1.0).contains(&v)));
        let min = values.iter().cloned().fold(f64::MAX, f64::min);
        let max = values.iter().cloned().fold(f64::MIN, f64::max);
        assert!(max - min > 0.9, "rays should spread across the range: {min}..{max}");
        assert_ne!(unit_random(1, 0), unit_random(2, 0), "different seeds give different blasts");
    }

    #[test]
    fn a_wall_of_strong_blocks_shields_what_is_behind_it() {
        let r = Roster::new(&[]);
        let stone = crate::blocks::default_state("stone").unwrap();
        let obsidian = crate::blocks::default_state("obsidian").unwrap();
        let centre = BlockPos::new(0, 64, 0);
        r.set_block(BlockPos::new(-1, 64, 0), stone); // on the open side, next to the centre
        r.set_block(BlockPos::new(4, 64, 0), stone); // behind the wall
        for y in -3..=3 {
            for z in -3..=3 {
                r.set_block(BlockPos::new(2, 64 + y, z), obsidian);
            }
        }
        r.explode(centre, 4.0);
        assert_eq!(r.block(BlockPos::new(-1, 64, 0)), sanctum::AIR, "stone on the open side breaks");
        assert_eq!(r.block(BlockPos::new(4, 64, 0)), stone, "stone behind the obsidian wall is shielded");
    }

    #[test]
    fn the_centre_is_fifty_percent_stronger_than_the_power() {
        let r = Roster::new(&[]);
        let stone = crate::blocks::default_state("stone").unwrap();
        let centre = BlockPos::new(0, 64, 0);
        r.set_block(centre, stone); // stone's resistance is 4.5
        r.explode(centre, 3.0); // 3 * 1.5 = 4.5 at the centre, and the strongest ray is higher
        assert_eq!(r.block(centre), sanctum::AIR);
        let weaker = BlockPos::new(20, 64, 0);
        r.set_block(weaker, stone);
        r.explode(weaker, 1.0); // 1.0 * 1.5 * 1.3 at most, under stone's 4.5
        assert_eq!(r.block(weaker), stone);
    }

    #[test]
    fn an_explosion_breaks_a_block_that_is_already_cracked() {
        let r = Roster::new(&[]);
        let pos = BlockPos::new(0, 64, 0);
        r.set_block(pos, crate::blocks::default_state("stone").unwrap());
        r.set_damage(0, pos, 9.5, 15.0);
        let (broken, _) = r.explode(pos, 2.0);
        assert_eq!(broken, 1);
        assert_eq!(r.block(pos), sanctum::AIR);
    }

    #[test]
    fn a_dig_adds_damage_to_a_cracked_block() {
        let r = Roster::new(&[]);
        let pos = BlockPos::new(0, 64, 0);
        r.set_damage(0, pos, 4.0, 1000.0);
        r.start_dig(7, pos, 100.0);
        r.crack_step();
        assert!(r.damage_stage(pos) > 4.0);
    }

    /// Counts crack steps until the server asks for the block to break.
    fn steps_to_break(r: &Roster, events: &mut broadcast::Receiver<Event>, limit: usize) -> Option<usize> {
        for step in 1..=limit {
            r.crack_step();
            while let Ok(e) = events.try_recv() {
                if matches!(e, Event::BreakDue { .. }) {
                    return Some(step);
                }
            }
        }
        None
    }

    #[test]
    fn one_digger_breaks_on_time_and_damage_from_many_diggers_adds_up() {
        let r = Roster::new(&[]);
        let session = r.join("Steve", [2; 16], pose(0.5, 64.0, 0.5));
        let mut events = session.events;
        let pos = BlockPos::new(0, 64, 0);
        // Each digger adds 10 / ticks per step, so a block breaks after `ticks` steps alone.
        r.start_dig(1, pos, 20.0);
        assert_eq!(steps_to_break(&r, &mut events, 100), Some(20));

        // Two diggers on the same block add up, so it breaks in half the steps.
        r.start_dig(2, pos, 20.0);
        r.start_dig(3, pos, 20.0);
        assert_eq!(steps_to_break(&r, &mut events, 100), Some(10));
    }

    #[test]
    fn a_cancelled_dig_stops_adding_damage() {
        let r = Roster::new(&[]);
        let session = r.join("Steve", [2; 16], pose(0.5, 64.0, 0.5));
        let mut events = session.events;
        let pos = BlockPos::new(0, 64, 0);
        r.start_dig(session.me.entity_id, pos, 20.0);
        r.crack_step();
        r.cancel_dig(session.me.entity_id);
        let before = r.damage_stage(pos);
        assert!(!r.dig_active(session.me.entity_id, pos));
        assert_eq!(steps_to_break(&r, &mut events, 30), None);
        assert!(r.damage_stage(pos) <= before, "no digger, so the cracks only heal");
    }

    #[test]
    fn healing_sends_each_level_as_it_drops() {
        let r = Roster::new(&[]);
        let session = r.join("Steve", [2; 16], pose(0.5, 64.0, 0.5));
        let mut events = session.events;
        let pos = BlockPos::new(0, 64, 0);
        r.set_damage(0, pos, 3.0, 1.0); // one tick per level
        while events.try_recv().is_ok() {}
        let mut shown = Vec::new();
        for _ in 0..12 {
            std::thread::sleep(std::time::Duration::from_millis(60));
            r.crack_step();
            while let Ok(e) = events.try_recv() {
                if let Event::BreakStage { stage, .. } = e {
                    shown.push(stage);
                }
            }
        }
        assert!(shown.len() >= 2, "healing should send new levels as they drop: {shown:?}");
    }

    #[test]
    fn cracks_heal_over_time() {
        let r = Roster::new(&[]);
        let pos = BlockPos::new(0, 64, 0);
        r.set_damage(0, pos, 5.0, 1.0); // one tick per level: heals in 5 ticks
        assert!(r.damage_stage(pos) > 0.0);
        std::thread::sleep(std::time::Duration::from_millis(400));
        assert_eq!(r.damage_stage(pos), 0.0);
    }

    #[test]
    fn sneaking_and_sprinting_flags_are_stored_and_cleared() {
        let r = Roster::new(&[]);
        let session = r.join("Steve", [2; 16], pose(0.5, 64.0, 0.5));
        let id = session.me.entity_id;
        r.set_flag(id, FLAG_SNEAKING, true);
        r.set_flag(id, FLAG_SPRINTING, true);
        assert_eq!(r.flags_of(id), FLAG_SNEAKING | FLAG_SPRINTING);
        r.set_flag(id, FLAG_SNEAKING, false);
        assert_eq!(r.flags_of(id), FLAG_SPRINTING);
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
