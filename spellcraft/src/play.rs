//! Play state for protocol 767 (1.21.1): joins a player into a blank world.
//!
//! On join the server sends Login (Play), the spawn chunks, the player's
//! position, the tab list, every other player as an entity, and the player's
//! inventory. Then it relays movement, equipment, and animations between
//! players, sends Keep Alive every 15 seconds, and applies the client's
//! inventory changes. Chat and everything else are ignored.

use crate::placement;
use crate::windows;
use crate::breaking;
use crate::blocks;
use crate::command;
use crate::chunk;
use crate::config::Config;
use crate::registries::registry_index;
use crate::roster::{self, Event, Player, Pose, Roster, Session, SlotChange};
use crate::slot;
use incantation::{read_packet, write_packet, Packet, PacketRead, PacketWrite, Reader, Writer};
use sanctum::{BlockPos, ChunkPos};
use std::io;
use std::time::{Duration, Instant};
use tokio::sync::{broadcast, mpsc};
use tokio::time::interval;

// Clientbound IDs, protocol 767.
const LOGIN: i32 = 0x2B;
const GAME_STATE_CHANGE: i32 = 0x22;
const KEEP_ALIVE: i32 = 0x26;
const MAP_CHUNK: i32 = 0x27;
const UPDATE_LIGHT: i32 = 0x2A;
const PLAYER_ABILITIES: i32 = 0x38;
const SYNC_POSITION: i32 = 0x40;
const UPDATE_VIEW_POSITION: i32 = 0x54;
const SPAWN_POSITION: i32 = 0x56;
const CHUNK_BATCH_START: i32 = 0x0D;
const CHUNK_BATCH_FINISHED: i32 = 0x0C;
const SPAWN_ENTITY: i32 = 0x01;
const ENTITY_TELEPORT: i32 = 0x70;
const ENTITY_DESTROY: i32 = 0x42;
const ENTITY_HEAD_ROTATION: i32 = 0x48;
const ENTITY_ANIMATION: i32 = 0x03;
const ENTITY_EQUIPMENT: i32 = 0x5B;
const PLAYER_INFO: i32 = 0x3E;
const PLAYER_REMOVE: i32 = 0x3D;
const SET_SLOT: i32 = 0x15;
const WINDOW_ITEMS: i32 = 0x13;
const BLOCK_CHANGE: i32 = 0x09;
const WORLD_EVENT: i32 = 0x28;
const MULTI_BLOCK_CHANGE: i32 = 0x49;
// Background chunk streaming is set in `defaults/server.json`.

/// The chunks a player has, and the ones still to send, nearest and in front first.
struct ChunkStream {
    loaded: std::collections::HashSet<ChunkPos>,
    queue: std::collections::VecDeque<ChunkPos>,
    centre: ChunkPos,
    yaw: f32,
}

impl ChunkStream {
    /// At join the inner chunks are sent already, so they count as loaded.
    fn new(me: &Player, cfg: &Config) -> Self {
        let centre = chunk_of(me);
        let mut stream = Self {
            loaded: Default::default(),
            queue: Default::default(),
            centre,
            yaw: me.pose.yaw,
        };
        for dz in -cfg.simulation_distance..=cfg.simulation_distance {
            for dx in -cfg.simulation_distance..=cfg.simulation_distance {
                stream.loaded.insert(ChunkPos { x: centre.x + dx, z: centre.z + dz });
            }
        }
        stream.rebuild(cfg);
        stream
    }

    /// Queues every chunk in view that isn't loaded yet, nearest first. Chunks in
    /// the direction the player faces come before those behind them.
    fn rebuild(&mut self, cfg: &Config) {
        let radius = cfg.view_distance;
        let (fx, fz) = ((-self.yaw.to_radians()).sin() as f64, self.yaw.to_radians().cos() as f64);
        let mut todo: Vec<(f64, ChunkPos)> = Vec::new();
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                let pos = ChunkPos { x: self.centre.x + dx, z: self.centre.z + dz };
                if self.loaded.contains(&pos) {
                    continue;
                }
                let dist2 = (dx * dx + dz * dz) as f64;
                let ahead = (dx as f64) * fx + (dz as f64) * fz > 0.0;
                todo.push((if ahead { dist2 } else { dist2 * 2.0 }, pos));
            }
        }
        todo.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        self.queue = todo.into_iter().map(|(_, pos)| pos).collect();
    }
}

/// The chunk a player is standing in.
fn chunk_of(me: &Player) -> ChunkPos {
    BlockPos::new(me.pose.x.floor() as i32, 0, me.pose.z.floor() as i32).chunk()
}

/// Sends the next few queued chunks to a player, and rebuilds the queue when they move to a new chunk.
async fn stream_chunks<W: PacketWrite>(
    w: &mut W,
    roster: &Roster,
    cfg: &Config,
    me: &Player,
    stream: &mut ChunkStream,
    syncs: &mut std::collections::HashMap<SectionKey, SectionSync>,
) -> io::Result<()> {
    let plains = registry_index("minecraft:worldgen/biome", PLAINS)
        .ok_or_else(|| io::Error::other("plains missing from registry"))?;
    let centre = chunk_of(me);
    if centre != stream.centre {
        stream.centre = centre;
        stream.rebuild(cfg);
    }
    stream.yaw = me.pose.yaw;
    let now = Instant::now();
    let mut batch = Vec::new();
    while batch.len() < cfg.stream_chunks_per_tick {
        let Some(pos) = stream.queue.pop_front() else { break };
        if stream.loaded.contains(&pos) {
            continue;
        }
        stream.loaded.insert(pos);
        batch.push(pos);
    }
    if batch.is_empty() {
        return Ok(());
    }
    write_packet(w, CHUNK_BATCH_START, &[]).await?;
    for pos in &batch {
        let chunk = roster.world().chunk(*pos);
        write_packet(w, MAP_CHUNK, &chunk::map_chunk(&chunk, plains)?).await?;
        write_packet(w, UPDATE_LIGHT, &chunk::update_light(&chunk)).await?;
        // The client now has this chunk as it is, so its sections start from here.
        for section in 0..sanctum::SECTION_COUNT {
            let hash = section_hash(&chunk.section_states(section));
            syncs.insert((pos.x, section, pos.z), SectionSync { hash, checked: now });
        }
    }
    let mut done = Writer::new();
    done.varint(batch.len() as i32);
    write_packet(w, CHUNK_BATCH_FINISHED, &done.into_bytes()).await
}

/// How often the server checks chunk sections for changes. Each section has
/// its own interval, set by its distance from the player (see `sync_interval`).
const SYNC_CHECK_EVERY: Duration = Duration::from_secs(5);

/// A chunk section, by chunk X, section index (0 is the bottom), and chunk Z.
type SectionKey = (i32, usize, i32);

/// What the server last knew of a section, and when it was last checked.
struct SectionSync {
    hash: u64,
    checked: Instant,
}

/// How often a section is checked, by its distance in chunks from the player:
/// nearby sections change-check every pass, far ones much less often.
fn sync_interval(distance: i32) -> Duration {
    match distance {
        0..=1 => Duration::from_secs(5),
        2..=3 => Duration::from_secs(15),
        _ => Duration::from_secs(60),
    }
}

/// A hash of one 16 x 16 x 16 section's block states.
fn section_hash(states: &[u16]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    states.hash(&mut hasher);
    hasher.finish()
}

/// Checks the sections near a player against what was last known. A changed section
/// is sent in full, as block changes. With `send` false the state is only recorded,
/// which is how the baseline is set when the player joins.
async fn sync_sections<W: PacketWrite>(
    w: &mut W,
    roster: &Roster,
    cfg: &Config,
    me: &Player,
    syncs: &mut std::collections::HashMap<SectionKey, SectionSync>,
    loaded: &std::collections::HashSet<ChunkPos>,
    now: Instant,
    send: bool,
) -> io::Result<()> {
    let centre = BlockPos::new(me.pose.x.floor() as i32, 0, me.pose.z.floor() as i32).chunk();
    let radius = cfg.simulation_distance;
    let mut changed: Vec<(BlockPos, u16)> = Vec::new();
    for dz in -radius..=radius {
        for dx in -radius..=radius {
            let pos = ChunkPos { x: centre.x + dx, z: centre.z + dz };
            if !loaded.contains(&pos) {
                continue; // the client doesn't have this chunk yet; streaming will send it
            }
            let distance = dx.abs().max(dz.abs());
            let interval = sync_interval(distance);
            let chunk = roster.world().chunk(pos);
            for section in 0..sanctum::SECTION_COUNT {
                let key = (pos.x, section, pos.z);
                let due = syncs.get(&key).is_none_or(|s| now.duration_since(s.checked) >= interval);
                if !due {
                    continue;
                }
                let states = chunk.section_states(section);
                let hash = section_hash(&states);
                match syncs.get_mut(&key) {
                    Some(known) => {
                        known.checked = now;
                        if known.hash != hash {
                            known.hash = hash;
                            if send {
                                changed.extend(section_block_changes(pos, section, &states));
                            }
                        }
                    }
                    None => {
                        syncs.insert(key, SectionSync { hash, checked: now });
                    }
                }
            }
        }
    }
    if changed.is_empty() {
        return Ok(());
    }
    send_block_changes(w, &changed).await
}

/// Every block of one section, as block changes at their world positions.
fn section_block_changes(chunk: ChunkPos, section: usize, states: &[u16]) -> Vec<(BlockPos, u16)> {
    let bottom = sanctum::MIN_Y + section as i32 * sanctum::CHUNK_SIZE;
    states
        .iter()
        .enumerate()
        .map(|(i, &state)| {
            let lx = (i % 16) as i32;
            let lz = ((i / 16) % 16) as i32;
            let ly = (i / 256) as i32;
            let pos = BlockPos::new(chunk.x * 16 + lx, bottom + ly, chunk.z * 16 + lz);
            (pos, state)
        })
        .collect()
}


const EXPLOSION: i32 = 0x20;
/// Particle types in 1.21.1: the big one for a large blast, and the small puff.
const PARTICLE_EXPLOSION_EMITTER: i32 = 21;
const PARTICLE_EXPLOSION: i32 = 22;
const SOUND_EXPLODE: &str = "minecraft:entity.generic.explode";
const STATISTICS: i32 = 0x04;
/// The statistic category for "mined" blocks, whose statistic ID is the block type ID.
const STAT_CATEGORY_MINED: i32 = 0;
/// World event 2001: a block broke. Its data is the broken block's state, which makes the particles and sound.
const EVENT_BLOCK_BREAK: i32 = 2001;
const ENTITY_UPDATE_ATTRIBUTES: i32 = 0x75;
/// Attribute key for `player.block_break_speed` in 1.21.1.
const ATTRIBUTE_BLOCK_BREAK_SPEED: i32 = 5;
/// The mining speed a survival player's own client uses. The client predicts its
/// break from this, so at this speed it never finishes a break before the server does,
/// and the server's break sound is the only one.
const SURVIVAL_MINING_SPEED: f64 = 0.02;
const SYSTEM_CHAT: i32 = 0x6C;
const ACKNOWLEDGE_DIGGING: i32 = 0x05;

// Serverbound IDs, protocol 767.
const SB_TELEPORT_CONFIRM: i32 = 0x00;
const SB_WINDOW_CLICK: i32 = 0x0E;
const SB_BLOCK_DIG: i32 = 0x24;
const SB_KEEP_ALIVE: i32 = 0x18;
const SB_POSITION: i32 = 0x1A;
const SB_POSITION_LOOK: i32 = 0x1B;
const SB_LOOK: i32 = 0x1C;
const SB_FLYING: i32 = 0x1D;
const SB_HELD_ITEM_SLOT: i32 = 0x2F;
const SB_CREATIVE_SLOT: i32 = 0x32;
const SB_ARM_ANIMATION: i32 = 0x36;
const SB_CLOSE_WINDOW: i32 = 0x0F;
const OPEN_WINDOW: i32 = 0x33;
/// The window ID a debug UI opens with. It's not the crafting window.
const WINDOW_DEBUG: i32 = 2;
/// The crafting table's window type in the 1.21.1 menu registry (after the crafter, at 7).
const WINDOW_TYPE_CRAFTING: i32 = 12;
/// The window ID a crafting table uses. The player's own inventory is window 0.
const WINDOW_CRAFTING: i32 = 1;
const SB_ENTITY_ACTION: i32 = 0x25;
const ENTITY_METADATA: i32 = 0x58;
const SB_USE_ITEM: i32 = 0x39;
const SB_BLOCK_PLACE: i32 = 0x38;
const SB_CHAT_COMMAND: i32 = 0x04;
/// Serverbound client settings: locale, view distance, chat, skin parts, and more.
const SB_SETTINGS: i32 = 0x0A;
const SB_CHAT_MESSAGE: i32 = 0x06;
const SB_TAB_COMPLETE: i32 = 0x0B;
const TAB_COMPLETE: i32 = 0x10;
const DECLARE_COMMANDS: i32 = 0x11;
const ENTITY_STATUS: i32 = 0x1F;

/// Entity status for operator level: 24 plus the level. The client uses it to
/// decide which menus, such as the gamemode switcher, it shows.
const STATUS_OP_LEVEL: i8 = 24;

/// Block dig statuses for dropping items and swapping hands (F key).
const DIG_DROP_STACK: i32 = 3;
const DIG_DROP_ITEM: i32 = 4;
const DIG_SWAP_HANDS: i32 = 6;
const DIG_CANCEL: i32 = 1;
const BLOCK_BREAK_ANIMATION: i32 = 0x06;
const BLOCK_ACTION: i32 = 0x08;
const SOUND_EFFECT: i32 = 0x68;
/// The blocks sound category, in vanilla's sound source order.
const SOUND_SOURCE_BLOCKS: i32 = 4;

/// Block dig statuses for breaking: start and finish. Creative breaks at once.
const DIG_BREAK_START: i32 = 0;
const DIG_BREAK_FINISH: i32 = 2;

/// Entity animation IDs: swing main arm, swing off hand.
const ANIMATION_SWING_MAIN: u8 = 0;
const ANIMATION_SWING_OFF: u8 = 3;

/// Entity type ID for `minecraft:player` in 1.21.1.
const ENTITY_TYPE_PLAYER: i32 = 128;

/// Player info actions: add player, update game mode, update listed.
const INFO_ADD_GAMEMODE_LISTED: u8 = 0x01 | 0x04 | 0x08;

/// Game event 13: the client waits for chunks before showing the world.
const EVENT_LEVEL_CHUNKS_LOAD_START: u8 = 13;

const OVERWORLD: &str = "minecraft:overworld";
const PLAINS: &str = "minecraft:plains";
const TELEPORT_ID: i32 = 1;

/// Player abilities: invulnerable, flying, allow flying, creative.
const ABILITIES_HOVER: i8 = 0x0F;
/// Player abilities for spectators: invulnerable, flying, allow flying.
const ABILITIES_SPECTATOR: i8 = 0x07;
/// Player info action: update game mode.
const INFO_UPDATE_GAMEMODE: u8 = 0x04;
/// Game event 3: change game mode, with the mode as a float.
const EVENT_CHANGE_GAMEMODE: u8 = 3;

const KEEP_ALIVE_EVERY: Duration = Duration::from_secs(15);
const KEEP_ALIVE_TIMEOUT: Duration = Duration::from_secs(30);

/// Joins the player, runs their session until they leave, and removes them
/// from the roster. `reader` is moved into a task that forwards packets.
pub async fn run<R, W>(
    reader: R,
    w: &mut W,
    name: &str,
    uuid: [u8; 16],
    skin_parts: u8,
    textures: Option<roster::Textures>,
    cfg: &Config,
    roster: &Roster,
) -> io::Result<()>
where
    R: PacketRead + Send + 'static,
    W: PacketWrite,
{
    let spawn = roster.spawn();
    let start = Pose {
        x: spawn.x as f64 + 0.5,
        y: spawn.y as f64,
        z: spawn.z as f64 + 0.5,
        yaw: 0.0,
        pitch: 0.0,
        on_ground: false,
    };
    let session = roster.join_skinned(name, uuid, start, textures);
    let entity_id = session.me.entity_id;
    // The client sent its skin layers during configuration, before the player existed.
    roster.set_skin_parts(entity_id, skin_parts);
    incantation::log_line!("[spellcraft] {name} joined the world");

    let result = session_loop(reader, w, cfg, roster, session).await;

    roster.leave(entity_id);
    incantation::log_line!("[spellcraft] {name} left");
    result
}

async fn session_loop<R, W>(reader: R, w: &mut W, cfg: &Config, roster: &Roster, mut session: Session) -> io::Result<()>
where
    R: PacketRead + Send + 'static,
    W: PacketWrite,
{
    let mut me = session.me.clone();
    send_join(w, roster, cfg, &me, &session.others).await?;
    let mined = roster.mined_counts(&me.name);
    if !mined.is_empty() {
        send_statistics(w, &mined).await?;
    }

    let (tx, mut rx) = mpsc::channel::<Packet>(64);
    tokio::spawn(async move {
        let mut reader = reader;
        while let Ok(packet) = read_packet(&mut reader).await {
            if tx.send(packet).await.is_err() {
                break;
            }
        }
    });

    let mut section_syncs: std::collections::HashMap<SectionKey, SectionSync> = std::collections::HashMap::new();
    // The client already has the join data, so the baseline is recorded now, not sent.
    let mut stream = ChunkStream::new(&me, cfg);
    sync_sections(w, roster, cfg, &me, &mut section_syncs, &stream.loaded, Instant::now(), false).await?;
    let mut streaming = interval(Duration::from_millis(cfg.stream_interval_ms));
    let mut resync = interval(SYNC_CHECK_EVERY);
    resync.tick().await;
    let mut ticker = interval(KEEP_ALIVE_EVERY);
    ticker.tick().await; // the first tick fires at once; start the count now
    let mut next_id: i64 = 0;
    let mut last_reply = Instant::now();

    loop {
        tokio::select! {
            _ = ticker.tick() => {
                if last_reply.elapsed() > KEEP_ALIVE_TIMEOUT {
                    incantation::log_line!("[spellcraft] {} timed out", me.name);
                    break;
                }
                next_id += 1;
                let mut body = Writer::new();
                body.i64(next_id);
                write_packet(w, KEEP_ALIVE, &body.into_bytes()).await?;
            }
            _ = resync.tick() => {
                sync_sections(w, roster, cfg, &me, &mut section_syncs, &stream.loaded, Instant::now(), true).await?;
            }
            _ = streaming.tick() => {
                stream_chunks(w, roster, cfg, &me, &mut stream, &mut section_syncs).await?;
            }
            packet = rx.recv() => {
                let Some(packet) = packet else { break };
                if packet.id == SB_KEEP_ALIVE {
                    last_reply = Instant::now();
                } else {
                    on_packet(w, roster, &mut me, packet).await?;
                }
            }
            event = session.events.recv() => match event {
                Ok(event) => show(w, roster, &me, event).await?,
                // Fell behind the broadcast and some events were dropped. Re-check the nearby
                // sections so the block states on this client match the server's again.
                Err(broadcast::error::RecvError::Lagged(_)) => {
                    sync_sections(w, roster, cfg, &me, &mut section_syncs, &stream.loaded, Instant::now(), true).await?;
                }
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    }
    Ok(())
}

/// Handles one packet from the client. Packets this server doesn't use are ignored.
/// A packet that fails to parse is reported with its ID, name, and bytes.
async fn on_packet<W: PacketWrite>(w: &mut W, roster: &Roster, me: &mut Player, packet: Packet) -> io::Result<()> {
    match handle_packet(w, roster, me, &packet).await {
        Ok(()) => Ok(()),
        Err(e) => Err(describe_packet_error(e, &packet)),
    }
}

/// Largest packet body printed in full in an error. Longer ones are cut off.
const MAX_DUMP_BYTES: usize = 2048;

/// Adds the packet's ID, name, size, and bytes to a parse error.
fn describe_packet_error(e: io::Error, packet: &Packet) -> io::Error {
    let shown = packet.data.len().min(MAX_DUMP_BYTES);
    let hex: Vec<String> = packet.data[..shown].iter().map(|b| format!("{b:02x}")).collect();
    let cut = if packet.data.len() > shown { " ... (cut off)" } else { "" };
    io::Error::new(
        e.kind(),
        format!(
            "bad packet {:#04x} ({}), {} bytes: {e}\n  bytes: {}{cut}",
            packet.id,
            serverbound_name(packet.id),
            packet.data.len(),
            hex.join(" ")
        ),
    )
}

fn serverbound_name(id: i32) -> &'static str {
    match id {
        SB_TELEPORT_CONFIRM => "teleport_confirm",
        SB_WINDOW_CLICK => "window_click",
        SB_BLOCK_DIG => "block_dig",
        SB_KEEP_ALIVE => "keep_alive",
        SB_POSITION => "position",
        SB_POSITION_LOOK => "position_look",
        SB_LOOK => "look",
        SB_FLYING => "flying",
        SB_HELD_ITEM_SLOT => "held_item_slot",
        SB_CREATIVE_SLOT => "set_creative_slot",
        SB_ARM_ANIMATION => "arm_animation",
        SB_USE_ITEM => "use_item",
        _ => "other",
    }
}

async fn handle_packet<W: PacketWrite>(w: &mut W, roster: &Roster, me: &mut Player, packet: &Packet) -> io::Result<()> {
    let id = me.entity_id;
    match packet.id {
        SB_POSITION | SB_POSITION_LOOK | SB_LOOK | SB_FLYING => {
            if let Some(pose) = read_movement(packet.id, &packet.data, me.pose)? {
                me.pose = pose;
                roster.moved(id, pose);
            }
        }
        SB_HELD_ITEM_SLOT => {
            let slot = Reader::new(&packet.data).u16()? as usize;
            if slot < roster::HOTBAR_SIZE {
                me.held = slot;
                roster.set_held(id, slot);
            }
        }
        SB_CREATIVE_SLOT => {
            // Creative players set a slot directly. The client already shows it.
            let mut rd = Reader::new(&packet.data);
            let slot = rd.u16()? as i16;
            if slot >= 0 {
                let item = slot::read_slot(&mut rd)?;
                roster.apply_client(id, vec![(slot as usize, item)], None, None);
            }
        }
        SB_WINDOW_CLICK => {
            // The client sends the slots its click changed, and the result on the cursor.
            // Only the player's own inventory (window 0) is tracked.
            let mut rd = Reader::new(&packet.data);
            let window = rd.varint()?;
            let state_id = rd.varint()?;
            rd.skip(2 + 1)?; // clicked slot, mouse button
            rd.varint()?; // mode
            let count = rd.varint()?;
            let mut changes: Vec<SlotChange> = Vec::new();
            let mut outside = false;
            for _ in 0..count {
                let location = rd.u16()? as i16;
                // Location -999 is a click outside the window, which drops the cursor.
                outside |= location == -999;
                let item = slot::read_slot(&mut rd)?;
                if location >= 0 {
                    changes.push((location as usize, item));
                }
            }
            let cursor = slot::read_slot(&mut rd)?;
            if window == 0 {
                roster.apply_client(id, changes, Some(cursor), Some(state_id));
            } else if window == WINDOW_CRAFTING && roster.crafting_open(id) {
                roster.apply_crafting_click(id, changes, cursor, state_id, outside);
                send_crafting_window(w, roster, id).await?;
            } else if window == windows::TEMP_WINDOW_ID && roster.temp_open(id) {
                roster.apply_temp_click(id, changes, cursor, state_id, outside);
                send_temp_window(w, roster, id).await?;
            }
        }
        SB_BLOCK_DIG => {
            // Drops and the F key change the inventory on the server, so the client is updated to match.
            let mut rd = Reader::new(&packet.data);
            let status = rd.varint()?;
            let (x, y, z) = rd.block_pos()?;
            rd.u8()?; // face
            let sequence = rd.varint()?;
            let changes = match status {
                DIG_BREAK_START | DIG_BREAK_FINISH => {
                    let pos = BlockPos::new(x, y, z);
                    let creative = roster.gamemode_of(id) == 1;
                    if status == DIG_BREAK_START {
                        if creative {
                            break_block(w, roster, pos, id, false).await?;
                        } else {
                            // Survival: the break happens on finish, once enough time has passed.
                            let held = held_item(roster, id);
                            let held_ref = held.as_ref().map(|(n, i)| (n.as_str(), *i));
                            let block = placement::block_name(roster.block(pos)).unwrap_or("");
                            match breaking::break_ticks(block, held_ref) {
                                Some(ticks) if ticks == 0.0 => break_block(w, roster, pos, id, true).await?,
                                Some(ticks) => roster.start_dig(id, pos, ticks),
                                None => {}
                            }
                        }
                    } else if !creative && !roster.dig_active(id, pos) {
                        // Nothing to finish: put the real block back on the client.
                        // While a dig runs, the server decides when the block breaks.
                        send_block_change(w, pos, roster.block(pos)).await?;
                    }
                    Vec::new()
                }
                DIG_CANCEL => {
                    roster.cancel_dig(id);
                    Vec::new()
                }
                DIG_DROP_STACK => roster.drop_held(id, true),
                DIG_DROP_ITEM => roster.drop_held(id, false),
                DIG_SWAP_HANDS => roster.swap_hands(id),
                _ => Vec::new(),
            };
            sync_slots(w, roster, id, changes).await?;
            if status == DIG_BREAK_START || status == DIG_BREAK_FINISH {
                send_ack(w, sequence).await?;
            }
        }
        SB_USE_ITEM => {
            // Hand 0 is the main hand. Right-clicking armour wears it.
            if Reader::new(&packet.data).varint()? == 0 {
                let changes = roster.wear_from_hand(id);
                sync_slots(w, roster, id, changes).await?;
            }
        }
        SB_BLOCK_PLACE => {
            // The block placed is the held item's block, on the face beside the clicked block.
            let mut rd = Reader::new(&packet.data);
            let hand = rd.varint()?;
            let (x, y, z) = rd.block_pos()?;
            let direction = rd.varint()?;
            let cursor_x = rd.f32()?;
            let cursor_y = rd.f32()?;
            let cursor_z = rd.f32()?;
            rd.skip(1)?; // inside-block flag
            let sequence = rd.varint()?;
            // Right-clicking a door, trapdoor, or lever toggles it, and places nothing.
            let clicked = BlockPos::new(x, y, z);
            let clicked_state = roster.block(clicked);
            if placement::is_door(clicked_state) {
                toggle_door(w, roster, clicked, clicked_state).await?;
                send_ack(w, sequence).await?;
                return Ok(());
            }
            // A block that keeps no items (anvil, grindstone, ...) opens its window, and places nothing.
            // Sneaking places a block on a container instead of opening it.
            let sneaking = roster.flags_of(id) & roster::FLAG_SNEAKING != 0;
            if let Some(kind) = placement::block_name(clicked_state).and_then(windows::for_block).filter(|_| !sneaking) {
                if roster.open_temp(id, kind, clicked) {
                    send_open_temp(w, roster, id, kind).await?;
                }
                send_ack(w, sequence).await?;
                return Ok(());
            }
            // A crafting table opens its grid, and places nothing.
            if placement::block_name(clicked_state) == Some("crafting_table") && !sneaking {
                if roster.open_crafting(id, clicked) {
                    send_open_crafting(w, roster, id).await?;
                }
                send_ack(w, sequence).await?;
                return Ok(());
            }
            // Trapdoors and levers switch on their own block.
            if let Some(next) = placement::toggled(clicked_state) {
                if roster.set_block(clicked, next) {
                    send_block_change(w, clicked, next).await?;
                }
                send_ack(w, sequence).await?;
                return Ok(());
            }
            // A slab placed into the same slab doubles it, and uses the item. That's the clicked
            // slab's open face, or the slab beside the clicked block that the placement enters.
            let held_block = roster
                .item_in_hand(id, hand == 1)
                .as_deref()
                .and_then(crate::roster::slot_item_id)
                .and_then(blocks::block_for_item);
            let beside = offset(clicked, direction);
            let doubled = held_block.and_then(|h| {
                placement::double_slab(clicked_state, h, direction, cursor_y)
                    .map(|s| (clicked, s))
                    .or_else(|| {
                        placement::double_slab(roster.block(beside), h, placement::opposite_face(direction), cursor_y)
                            .map(|s| (beside, s))
                    })
            });
            if let Some((at, doubled)) = doubled {
                if roster.set_block(at, doubled) {
                    send_block_change(w, at, doubled).await?;
                    if roster.gamemode_of(id) != 1 {
                        let changes = roster.consume_in_hand(id, hand == 1);
                        sync_slots(w, roster, id, changes).await?;
                    }
                }
                send_ack(w, sequence).await?;
                return Ok(());
            }
            let held = roster.item_in_hand(id, hand == 1);
            let state = held
                .as_deref()
                .and_then(crate::roster::slot_item_id)
                .and_then(blocks::block_for_item)
                .map(|item_state| {
                    let placed = placement::state_for_placement_at(
                        item_state,
                        direction,
                        cursor_y,
                        roster.yaw_of(id),
                        roster.pitch_of(id),
                    );
                    // Full blocks beside the door, counted over its lower and upper halves.
                    let (left_full, right_full) = match placement::door_sides(placed) {
                        Some((left, right)) => {
                            let at = offset_pos(offset(BlockPos::new(x, y, z), direction), left);
                            let count = |o: BlockPos| -> u8 {
                                [o, shifted(o, (0, 1, 0))]
                                    .iter()
                                    .filter(|p| placement::is_full(roster.block(**p)))
                                    .count() as u8
                            };
                            (count(at), count(offset_pos(offset(BlockPos::new(x, y, z), direction), right)))
                        }
                        None => (0, 0),
                    };
                    placement::door_hinge(placed, cursor_x, cursor_z, left_full, right_full)
                });
            // Spectators place nothing. Creative mode keeps the item; other modes use one.
            let mode = roster.gamemode_of(id);
            if let Some(state) = state.filter(|_| mode != SPECTATOR) {
                let pos = offset(BlockPos::new(x, y, z), direction);
                // Two-block items (doors, beds) need the second position free, and place both halves.
                let second = placement::second_half(state).map(|(off, st)| (shifted(pos, off), st));
                // Doors need a solid block beneath them.
                let supported = !placement::is_door(state) || placement::is_full(roster.block(shifted(pos, (0, -1, 0))));
                // The target must be empty (or a plant or liquid), and never the clicked block itself.
                // Refused placements keep the item.
                let open_target = |p: BlockPos| p != clicked && placement::replaceable(roster.block(p));
                let fits = supported
                    && open_target(pos)
                    && !roster.blocked_by_player(pos, state)
                    && match second {
                        Some((other, other_state)) => {
                            open_target(other) && !roster.blocked_by_player(other, other_state)
                        }
                        None => true,
                    };
                if fits && roster.set_block(pos, state) {
                    // Sent before the acknowledgement, so the client doesn't drop its prediction early.
                    send_block_change(w, pos, state).await?;
                    if let Some((other, other_state)) = second {
                        if roster.set_block(other, other_state) {
                            send_block_change(w, other, other_state).await?;
                        }
                    }
                    if mode != 1 {
                        let changes = roster.consume_in_hand(id, hand == 1);
                        sync_slots(w, roster, id, changes).await?;
                    }
                } else {
                    // Refused: send the real block back so the client drops its prediction.
                    send_block_change(w, pos, roster.block(pos)).await?;
                }
            }
            send_ack(w, sequence).await?;
        }
        SB_ARM_ANIMATION => {
            let hand = Reader::new(&packet.data).varint()?;
            roster.swing(id, hand == 1);
        }
        SB_CLOSE_WINDOW => {
            // The client closed a window. Crafting items go back to the inventory.
            let closed = Reader::new(&packet.data).varint()?;
            if closed == WINDOW_CRAFTING {
                let changes = roster.close_crafting(id);
                sync_slots(w, roster, id, changes).await?;
            } else if closed == windows::TEMP_WINDOW_ID {
                roster.close_temp(id);
            }
        }
        SB_ENTITY_ACTION => {
            // Start and stop sneaking (0 and 1), start and stop sprinting (3 and 4).
            let mut rd = Reader::new(&packet.data);
            let _entity = rd.varint()?;
            match rd.varint()? {
                0 => roster.set_flag(id, roster::FLAG_SNEAKING, true),
                1 => roster.set_flag(id, roster::FLAG_SNEAKING, false),
                3 => roster.set_flag(id, roster::FLAG_SPRINTING, true),
                4 => roster.set_flag(id, roster::FLAG_SPRINTING, false),
                _ => {}
            }
        }
        SB_CHAT_MESSAGE => {
            // Plain chat goes to everyone. The message is capped at 256 characters.
            let text = Reader::new(&packet.data).string(256)?;
            roster.broadcast(format!("<{}> {}", me.name, text));
        }
        SB_SETTINGS => {
            // Locale, view distance, chat flags, and chat colours come first; the skin parts follow.
            let mut rd = Reader::new(&packet.data);
            rd.string(16)?; // locale
            rd.u8()?; // view distance
            rd.varint()?; // chat flags
            rd.bool()?; // chat colours
            let parts = rd.u8()?;
            roster.set_skin_parts(id, parts);
        }
        SB_TAB_COMPLETE => {
            let mut rd = Reader::new(&packet.data);
            let transaction = rd.varint()?;
            let text = rd.string(32767)?;
            let c = command::completions_for(roster, &me.name, roster.level(&me.name), &text);
            let mut body = Writer::new();
            body.varint(transaction);
            body.varint(c.start as i32);
            body.varint(c.length as i32);
            body.varint(c.matches.len() as i32);
            for name in &c.matches {
                body.string(name);
                body.bool(false); // no tooltip
            }
            write_packet(w, TAB_COMPLETE, &body.into_bytes()).await?;
        }
        SB_CHAT_COMMAND => {
            // Commands answer only the sender.
            let line = Reader::new(&packet.data).string(32767)?;
            let level = roster.level(&me.name);
            for reply in command::run(roster, &me.name, level, &line) {
                send_system(w, &reply).await?;
            }
        }
        SB_TELEPORT_CONFIRM => {}
        _ => {} // chat, settings, and other input: ignored for now
    }
    Ok(())
}

/// Acknowledges a dig or place, so the client stops waiting on its prediction.
/// Toggles a door open or closed, on both of its halves.
async fn toggle_door<W: PacketWrite>(w: &mut W, roster: &Roster, pos: BlockPos, state: u16) -> io::Result<()> {
    let Some(open) = placement::bool_property(state, "open") else {
        return Ok(());
    };
    let next = placement::with_bool(state, "open", !open);
    if roster.set_block(pos, next) {
        send_block_change(w, pos, next).await?;
    }
    if let Some(off) = placement::partner_offset(state) {
        let other = shifted(pos, off);
        let other_state = roster.block(other);
        if placement::same_block(state, other_state) {
            let other_next = placement::with_bool(other_state, "open", !open);
            if roster.set_block(other, other_next) {
                send_block_change(w, other, other_next).await?;
            }
        }
    }
    Ok(())
}

/// Breaks a two-block item (door or bed) at `pos`, and its other half.
async fn remove_pair<W: PacketWrite>(w: &mut W, roster: &Roster, pos: BlockPos, state: u16) -> io::Result<()> {
    if roster.set_block(pos, sanctum::AIR) {
        send_block_change(w, pos, sanctum::AIR).await?;
    }
    if let Some(off) = placement::partner_offset(state) {
        let other = shifted(pos, off);
        if placement::same_block(state, roster.block(other)) && roster.set_block(other, sanctum::AIR) {
            send_block_change(w, other, sanctum::AIR).await?;
        }
    }
    Ok(())
}

/// Breaks the block at `pos`, and tells everyone. A two-block item breaks its
/// other half, and a door standing on the broken block falls with it.
async fn break_block<W: PacketWrite>(
    w: &mut W,
    roster: &Roster,
    pos: BlockPos,
    digger: i32,
    digger_hears: bool,
) -> io::Result<()> {
    if let Some(before) = roster.take_block(pos) {
        // Sent before the acknowledgement, so the client doesn't drop its prediction early.
        send_block_change(w, pos, sanctum::AIR).await?;
        // A creative client breaks at once and plays its own sound, so it is skipped. A
        // survival client is slowed (see SURVIVAL_MINING_SPEED), so the server's sound is the
        // only one, and everyone hears it.
        let except = if digger_hears { 0 } else { digger };
        roster.world_event(EVENT_BLOCK_BREAK, pos, before as i32, except);
        if let Some(id) = placement::block_name(before).and_then(crate::blocks::block_id) {
            roster.record_mined(digger, id);
        }
        roster.set_damage(0, pos, 0.0, 1.0); // a broken block loses its cracks
        // A container's items go to whoever broke it.
        let changes = roster.break_container(digger, pos);
        if !changes.is_empty() {
            sync_slots(w, roster, digger, changes).await?;
        }
        if let Some(off) = placement::partner_offset(before) {
            let other = shifted(pos, off);
            if placement::same_block(before, roster.block(other)) && roster.set_block(other, sanctum::AIR) {
                send_block_change(w, other, sanctum::AIR).await?;
            }
        }
        let above = shifted(pos, (0, 1, 0));
        let above_state = roster.block(above);
        if placement::is_door(above_state) && placement::partner_offset(above_state) == Some((0, 1, 0)) {
            remove_pair(w, roster, above, above_state).await?;
        }
    }
    Ok(())
}

/// The held item in the main hand: its name without the namespace, and its ID.
fn held_item(roster: &Roster, entity_id: i32) -> Option<(String, i32)> {
    let slot = roster.item_in_hand(entity_id, false)?;
    let item = roster::slot_item_id(&slot)?;
    let (name, _) = crate::item_names::ITEM_IDS.iter().find(|(_, i)| *i == item)?;
    Some((name.trim_start_matches("minecraft:").to_string(), item))
}

async fn send_ack<W: PacketWrite>(w: &mut W, sequence: i32) -> io::Result<()> {
    let mut body = Writer::new();
    body.varint(sequence);
    write_packet(w, ACKNOWLEDGE_DIGGING, &body.into_bytes()).await
}

/// Shows a chat line to a client. The text is a root string tag, which is
/// how Minecraft writes a plain text component.
async fn send_system<W: PacketWrite>(w: &mut W, text: &str) -> io::Result<()> {
    let end = text.len().min(u16::MAX as usize);
    let mut body = Writer::new();
    body.bytes(&[0x08]); // TAG_String, unnamed root
    body.u16(end as u16);
    body.bytes(&text.as_bytes()[..end]);
    body.bool(false); // not the action bar
    write_packet(w, SYSTEM_CHAT, &body.into_bytes()).await
}

/// Abilities for a game mode: creative and spectator can fly, and only
/// creative is invulnerable and instant-breaking. Survival and adventure have none.
fn abilities_for(mode: u8) -> i8 {
    match mode {
        1 => ABILITIES_HOVER,
        3 => ABILITIES_SPECTATOR,
        _ => 0,
    }
}

async fn send_abilities<W: PacketWrite>(w: &mut W, mode: u8) -> io::Result<()> {
    let mut body = Writer::new();
    body.i8(abilities_for(mode));
    body.f32(0.05); // flying speed
    body.f32(0.1); // walking speed
    write_packet(w, PLAYER_ABILITIES, &body.into_bytes()).await
}

/// Tells a client its own game mode: the game event, then its abilities.
async fn send_game_mode<W: PacketWrite>(w: &mut W, mode: u8) -> io::Result<()> {
    let mut event = Writer::new();
    event.u8(EVENT_CHANGE_GAMEMODE);
    event.f32(mode as f32);
    write_packet(w, GAME_STATE_CHANGE, &event.into_bytes()).await?;
    send_abilities(w, mode).await
}

/// Tells every client a player's game mode, for the tab list.
async fn send_game_mode_info<W: PacketWrite>(w: &mut W, uuid: [u8; 16], mode: u8) -> io::Result<()> {
    let mut body = Writer::new();
    body.u8(INFO_UPDATE_GAMEMODE);
    body.varint(1);
    body.uuid(&uuid);
    body.varint(mode as i32);
    write_packet(w, PLAYER_INFO, &body.into_bytes()).await
}

/// Sets a player's own mining speed on their client: slow for survival, normal for creative.
async fn send_mining_speed<W: PacketWrite>(w: &mut W, entity_id: i32, mode: u8) -> io::Result<()> {
    let speed = if mode == 1 { 1.0 } else { SURVIVAL_MINING_SPEED };
    let mut body = Writer::new();
    body.varint(entity_id);
    body.varint(1);
    body.varint(ATTRIBUTE_BLOCK_BREAK_SPEED);
    body.f64(speed);
    body.varint(0); // no modifiers
    write_packet(w, ENTITY_UPDATE_ATTRIBUTES, &body.into_bytes()).await
}

/// Shows a line above the hotbar, at the bottom of the screen.
async fn send_action_bar<W: PacketWrite>(w: &mut W, text: &str) -> io::Result<()> {
    let end = text.len().min(u16::MAX as usize);
    let mut body = Writer::new();
    body.bytes(&[0x08]); // TAG_String, unnamed root
    body.u16(end as u16);
    body.bytes(&text.as_bytes()[..end]);
    body.bool(true); // action bar
    write_packet(w, SYSTEM_CHAT, &body.into_bytes()).await
}

/// Tells a client its operator level, so the client shows the menus that level allows.
async fn send_op_level<W: PacketWrite>(w: &mut W, entity_id: i32, level: u8) -> io::Result<()> {
    let mut body = Writer::new();
    body.i32(entity_id);
    body.bytes(&[(STATUS_OP_LEVEL + level as i8) as u8]);
    write_packet(w, ENTITY_STATUS, &body.into_bytes()).await
}

/// Tells a client a block now has this state.
/// Plays a block sound at the middle of a block. Positions are sent in eighths of a block.
async fn send_sound<W: PacketWrite>(w: &mut W, pos: BlockPos, sound_id: i32) -> io::Result<()> {
    let mut body = Writer::new();
    // The registry ID as-is. Adding one plays the next sound in the list (chest open plays a chicken).
    body.varint(sound_id);
    body.varint(SOUND_SOURCE_BLOCKS);
    body.bytes(&(pos.x * 8 + 4).to_be_bytes());
    body.bytes(&(pos.y * 8 + 4).to_be_bytes());
    body.bytes(&(pos.z * 8 + 4).to_be_bytes());
    body.bytes(&1.0f32.to_be_bytes()); // volume
    body.bytes(&1.0f32.to_be_bytes()); // pitch
    body.bytes(&0i64.to_be_bytes()); // seed
    write_packet(w, SOUND_EFFECT, &body.into_bytes()).await
}

/// Opens (viewers above zero) or closes a container's lid. Action 1 is the lid, and the
/// value is how many people are looking into it.
async fn send_block_action<W: PacketWrite>(w: &mut W, pos: BlockPos, viewers: i32, block_id: i32) -> io::Result<()> {
    let mut body = Writer::new();
    body.block_pos(pos.x, pos.y, pos.z);
    body.u8(1);
    body.u8(viewers.clamp(0, 255) as u8);
    body.varint(block_id);
    write_packet(w, BLOCK_ACTION, &body.into_bytes()).await
}

/// Shows a block's crack stage to the client: 0 to 9, or -1 to clear.
async fn send_break_stage<W: PacketWrite>(w: &mut W, entity_id: i32, pos: BlockPos, stage: i8) -> io::Result<()> {
    let mut body = Writer::new();
    body.varint(entity_id);
    body.block_pos(pos.x, pos.y, pos.z);
    body.u8(stage as u8);
    write_packet(w, BLOCK_BREAK_ANIMATION, &body.into_bytes()).await
}

/// Sets this player's statistics to these totals: (block type ID, count) pairs for "mined".
async fn send_statistics<W: PacketWrite>(w: &mut W, counts: &[(i32, i32)]) -> io::Result<()> {
    let mut body = Writer::new();
    body.varint(counts.len() as i32);
    for &(block, value) in counts {
        body.varint(STAT_CATEGORY_MINED);
        body.varint(block);
        body.varint(value);
    }
    write_packet(w, STATISTICS, &body.into_bytes()).await
}

/// Sends many block changes, one packet per chunk section.
async fn send_block_changes<W: PacketWrite>(w: &mut W, changes: &[(BlockPos, u16)]) -> io::Result<()> {
    let mut sections: std::collections::BTreeMap<(i32, i32, i32), Vec<(BlockPos, u16)>> = std::collections::BTreeMap::new();
    for &(pos, state) in changes {
        let key = (pos.x.div_euclid(16), pos.y.div_euclid(16), pos.z.div_euclid(16));
        sections.entry(key).or_default().push((pos, state));
    }
    for ((sx, sy, sz), entries) in sections {
        let mut body = Writer::new();
        // Section position: x, z, then y, in the packet's bitfield layout.
        let section = ((sx as i64 & 0x3F_FFFF) << 42) | ((sz as i64 & 0x3F_FFFF) << 20) | (sy as i64 & 0xF_FFFF);
        body.i64(section);
        body.varint(entries.len() as i32);
        for (pos, state) in entries {
            // Each record: the block state, then the block's position inside the section.
            let (lx, ly, lz) = (pos.x.rem_euclid(16), pos.y.rem_euclid(16), pos.z.rem_euclid(16));
            body.varint(((state as i32) << 12) | (lx << 8) | (lz << 4) | ly);
        }
        write_packet(w, MULTI_BLOCK_CHANGE, &body.into_bytes()).await?;
    }
    Ok(())
}

/// Plays an explosion's sound and particles. The blocks it breaks come separately as block changes,
/// so the packet doesn't remove any blocks itself.
async fn send_explosion<W: PacketWrite>(w: &mut W, center: BlockPos, power: f64) -> io::Result<()> {
    let mut body = Writer::new();
    body.f64(center.x as f64 + 0.5);
    body.f64(center.y as f64 + 0.5);
    body.f64(center.z as f64 + 0.5);
    body.f32(power as f32);
    body.varint(0); // affected block offsets: none
    body.f32(0.0); // player motion, x, y, z
    body.f32(0.0);
    body.f32(0.0);
    body.varint(0); // block interaction: keep the blocks
    body.varint(PARTICLE_EXPLOSION);
    body.varint(PARTICLE_EXPLOSION_EMITTER);
    body.varint(0); // sound: an inline sound event...
    body.string(SOUND_EXPLODE); // ...named here
    body.bool(false); // with no fixed range
    write_packet(w, EXPLOSION, &body.into_bytes()).await
}

/// Plays a world event for this player, such as a block break's particles and sound.
async fn send_world_event<W: PacketWrite>(w: &mut W, effect: i32, pos: BlockPos, data: i32) -> io::Result<()> {
    let mut body = Writer::new();
    body.i32(effect);
    body.block_pos(pos.x, pos.y, pos.z);
    body.i32(data);
    body.bool(false); // not global: only nearby players hear it
    write_packet(w, WORLD_EVENT, &body.into_bytes()).await
}

async fn send_block_change<W: PacketWrite>(w: &mut W, pos: BlockPos, state: u16) -> io::Result<()> {
    let mut body = Writer::new();
    body.block_pos(pos.x, pos.y, pos.z);
    body.varint(state as i32);
    write_packet(w, BLOCK_CHANGE, &body.into_bytes()).await
}

/// The block one step from `pos` on the given face. Faces are numbered as in
/// Minecraft: down, up, north, south, west, east.
fn offset_pos(pos: BlockPos, delta: (i32, i32, i32)) -> BlockPos {
    shifted(pos, delta)
}

/// The position `(dx, dy, dz)` away from `pos`.
fn shifted(pos: BlockPos, (dx, dy, dz): (i32, i32, i32)) -> BlockPos {
    BlockPos::new(pos.x + dx, pos.y + dy, pos.z + dz)
}

fn offset(pos: BlockPos, face: i32) -> BlockPos {
    match face {
        0 => BlockPos::new(pos.x, pos.y - 1, pos.z),
        1 => BlockPos::new(pos.x, pos.y + 1, pos.z),
        2 => BlockPos::new(pos.x, pos.y, pos.z - 1),
        3 => BlockPos::new(pos.x, pos.y, pos.z + 1),
        4 => BlockPos::new(pos.x - 1, pos.y, pos.z),
        5 => BlockPos::new(pos.x + 1, pos.y, pos.z),
        _ => pos,
    }
}

/// Sends the client the slots the server changed, so it matches.
async fn sync_slots<W: PacketWrite>(w: &mut W, roster: &Roster, entity_id: i32, changes: Vec<SlotChange>) -> io::Result<()> {
    let state_id = roster.state_id(entity_id);
    for (slot, item) in changes {
        send_slot(w, slot as i16, &item, state_id).await?;
    }
    Ok(())
}

/// Applies a movement packet to a pose. Returns `None` for packets that
/// don't change position or look.
fn read_movement(id: i32, data: &[u8], current: Pose) -> io::Result<Option<Pose>> {
    let mut rd = Reader::new(data);
    let pose = match id {
        SB_POSITION => {
            let (x, y, z) = (rd.f64()?, rd.f64()?, rd.f64()?);
            Pose { x, y, z, on_ground: rd.bool()?, ..current }
        }
        SB_POSITION_LOOK => {
            let (x, y, z) = (rd.f64()?, rd.f64()?, rd.f64()?);
            let (yaw, pitch) = (rd.f32()?, rd.f32()?);
            Pose { x, y, z, yaw, pitch, on_ground: rd.bool()? }
        }
        SB_LOOK => {
            let (yaw, pitch) = (rd.f32()?, rd.f32()?);
            Pose { yaw, pitch, on_ground: rd.bool()?, ..current }
        }
        SB_FLYING => Pose { on_ground: rd.bool()?, ..current },
        _ => return Ok(None),
    };
    Ok(Some(pose))
}

/// Sends everything a client needs before it can see the world.
async fn send_join<W: PacketWrite>(w: &mut W, roster: &Roster, cfg: &Config, me: &Player, others: &[Player]) -> io::Result<()> {
    let overworld = registry_index("minecraft:dimension_type", OVERWORLD)
        .ok_or_else(|| io::Error::other("overworld missing from registry"))?;
    let plains = registry_index("minecraft:worldgen/biome", PLAINS)
        .ok_or_else(|| io::Error::other("plains missing from registry"))?;

    // Login (Play).
    let mut login = Writer::new();
    login.i32(me.entity_id);
    login.bool(false); // hardcore
    login.varint(1);
    login.string(OVERWORLD);
    login.varint(cfg.max_players as i32);
    login.varint(cfg.view_distance);
    login.varint(cfg.simulation_distance);
    login.bool(false); // reduced debug info
    login.bool(true); // respawn screen
    login.bool(false); // limited crafting
    login.varint(overworld);
    login.string(OVERWORLD);
    login.i64(0); // hashed seed
    login.i8(me.gamemode as i8);
    login.u8(0xFF); // previous gamemode: none
    login.bool(false); // debug world
    login.bool(false); // superflat
    login.bool(false); // no last death location
    login.varint(0); // portal cooldown
    login.bool(false); // enforces secure chat
    write_packet(w, LOGIN, &login.into_bytes()).await?;
    write_packet(w, DECLARE_COMMANDS, &command::declare(roster.level(&me.name), roster.debug_utils())).await?;
    send_op_level(w, me.entity_id, roster.level(&me.name)).await?;

    // Chunks load before the client shows the world.
    let mut event = Writer::new();
    event.u8(EVENT_LEVEL_CHUNKS_LOAD_START);
    event.f32(0.0);
    write_packet(w, GAME_STATE_CHANGE, &event.into_bytes()).await?;

    let spawn_chunk = roster.spawn().chunk();
    let mut center = Writer::new();
    center.varint(spawn_chunk.x);
    center.varint(spawn_chunk.z);
    write_packet(w, UPDATE_VIEW_POSITION, &center.into_bytes()).await?;

    let radius = cfg.simulation_distance;
    let mut sent = 0;
    write_packet(w, CHUNK_BATCH_START, &[]).await?;
    for dz in -radius..=radius {
        for dx in -radius..=radius {
            let pos = ChunkPos { x: spawn_chunk.x + dx, z: spawn_chunk.z + dz };
            let chunk = roster.chunk(pos);
            write_packet(w, MAP_CHUNK, &chunk::map_chunk(&chunk, plains)?).await?;
            write_packet(w, UPDATE_LIGHT, &chunk::update_light(&chunk)).await?;
            sent += 1;
        }
    }
    let mut batch = Writer::new();
    batch.varint(sent);
    write_packet(w, CHUNK_BATCH_FINISHED, &batch.into_bytes()).await?;

    let spawn = roster.spawn();
    let mut spawn_pos = Writer::new();
    spawn_pos.i64(pack_position(spawn.x, spawn.y, spawn.z));
    spawn_pos.f32(0.0);
    write_packet(w, SPAWN_POSITION, &spawn_pos.into_bytes()).await?;

    let mut pos = Writer::new();
    pos.f64(me.pose.x);
    pos.f64(me.pose.y);
    pos.f64(me.pose.z);
    pos.f32(me.pose.yaw);
    pos.f32(me.pose.pitch);
    pos.u8(0); // absolute position on every axis
    pos.varint(TELEPORT_ID);
    write_packet(w, SYNC_POSITION, &pos.into_bytes()).await?;

    send_abilities(w, me.gamemode).await?;
    // The player's own skin layers, so their own character shows them too.
    send_metadata(w, me.entity_id, me.flags, me.skin_parts).await?;
    send_mining_speed(w, me.entity_id, me.gamemode).await?;

    send_window_items(w, me).await?;

    // Tab list and entities: everyone who is here, including this player.
    let others: Vec<Player> = others.iter().filter(|p| visible(me.gamemode, p.gamemode)).cloned().collect();
    let others = &others[..];
    let mut listed: Vec<&Player> = others.iter().collect();
    listed.push(me);
    send_player_info(w, &listed).await?;
    for other in others {
        send_spawn(w, other).await?;
        send_equipment(w, other).await?;
        // Their skin layers, and sneaking or sprinting, so they show from the first frame.
        send_metadata(w, other.entity_id, other.flags, other.skin_parts).await?;
    }
    Ok(())
}

/// Reacts to a roster event about another player. Events about this player
/// are already reflected in what the client has.
/// Game mode of a spectator. Spectators are hidden from everyone else.
const SPECTATOR: u8 = 3;

/// Whether a viewer in `viewer_mode` can see a player in `target_mode`.
/// Spectators are visible only to spectators.
fn visible(viewer_mode: u8, target_mode: u8) -> bool {
    target_mode != SPECTATOR || viewer_mode == SPECTATOR
}

/// Shows another player to a client: tab list, then the entity.
async fn show_player<W: PacketWrite>(w: &mut W, p: &Player) -> io::Result<()> {
    send_player_info(w, &[p]).await?;
    send_spawn(w, p).await?;
    send_equipment(w, p).await?;
    // Always sent: the skin layers are needed even when the player isn't sneaking or sprinting.
    send_metadata(w, p.entity_id, p.flags, p.skin_parts).await?;
    Ok(())
}

/// Entity metadata: the entity flags (index 0, shows sneaking and sprinting) and the player's
/// skin parts (index 17, which layers show). Both are bytes.
async fn send_metadata<W: PacketWrite>(w: &mut W, entity_id: i32, flags: u8, skin_parts: u8) -> io::Result<()> {
    const INDEX_SKIN_PARTS: u8 = 17;
    let mut body = Writer::new();
    body.varint(entity_id);
    body.u8(0); // index: entity flags
    body.varint(0); // type: byte
    body.u8(flags);
    body.u8(INDEX_SKIN_PARTS);
    body.varint(0); // type: byte
    body.u8(skin_parts);
    body.u8(0xff); // end of metadata
    write_packet(w, ENTITY_METADATA, &body.into_bytes()).await
}

/// Removes another player from a client: the entity, then the tab list.
async fn hide_player<W: PacketWrite>(w: &mut W, p: &Player) -> io::Result<()> {
    let mut destroy = Writer::new();
    destroy.varint(1);
    destroy.varint(p.entity_id);
    write_packet(w, ENTITY_DESTROY, &destroy.into_bytes()).await?;
    let mut body = Writer::new();
    body.varint(1);
    body.uuid(&p.uuid);
    write_packet(w, PLAYER_REMOVE, &body.into_bytes()).await
}

async fn show<W: PacketWrite>(w: &mut W, roster: &Roster, me: &Player, event: Event) -> io::Result<()> {
    let viewer = roster.gamemode_of(me.entity_id);
    match event {
        Event::Joined(p) if p.entity_id != me.entity_id && visible(viewer, p.gamemode) => {
            send_player_info(w, &[&p]).await?;
            send_spawn(w, &p).await?;
            send_equipment(w, &p).await
        }
        Event::Moved(p) if p.entity_id != me.entity_id && visible(viewer, p.gamemode) => {
            send_teleport(w, &p).await?;
            send_head_rotation(w, &p).await
        }
        Event::Equipped(p) if p.entity_id != me.entity_id && visible(viewer, p.gamemode) => send_equipment(w, &p).await,
        Event::BlockChanged { pos, state } => send_block_change(w, pos, state).await,
        Event::BreakStage { entity_id, pos, stage } => send_break_stage(w, entity_id, pos, stage).await,
        Event::BlockAction { pos, viewers, block_id } => send_block_action(w, pos, viewers, block_id).await,
        Event::Sound { pos, sound_id } => send_sound(w, pos, sound_id).await,
        // Someone else changed a container: a viewer of the same block is sent it again.
        Event::ContainerChanged { pos, except } if except != me.entity_id => {
            if roster.temp_position(me.entity_id) == Some(pos) {
                roster.reload_temp(me.entity_id);
                send_temp_window(w, roster, me.entity_id).await
            } else if roster.crafting_position(me.entity_id) == Some(pos) {
                roster.reload_crafting(me.entity_id);
                send_crafting_window(w, roster, me.entity_id).await
            } else {
                Ok(())
            }
        }
        // The server times the break: when the damage from all diggers is enough, every client breaks it.
        Event::BreakDue { pos, digger } => break_block(w, roster, pos, digger, true).await,
        Event::BlocksChanged { changes } => send_block_changes(w, &changes).await,
        Event::Mined { entity_id, block, value } if entity_id == me.entity_id => send_statistics(w, &[(block, value)]).await,
        Event::WorldEvent { except, .. } if except == me.entity_id => Ok(()),
        Event::WorldEvent { effect, pos, data, .. } => send_world_event(w, effect, pos, data).await,
        Event::Explosion { center, power } => send_explosion(w, center, power).await,
        Event::Chat(text) => send_system(w, &text).await,
        Event::SetSlot { entity_id, slot, item } if entity_id == me.entity_id => {
            send_slot(w, slot as i16, &item, roster.state_id(me.entity_id)).await
        }
        Event::Whisper { entity_id, text } if entity_id == me.entity_id => send_system(w, &text).await,
        Event::DebugWindow { entity_id, code } if entity_id == me.entity_id => {
            // Unknown codes can make the client ignore or close the window. The point is to see which code opens what.
            let mut body = Writer::new();
            body.varint(WINDOW_DEBUG);
            body.varint(code);
            body.bytes(&window_title("Crafting"));
            write_packet(w, OPEN_WINDOW, &body.into_bytes()).await
        }
        Event::Tps(tps) if roster.tps_on(me.entity_id) => send_action_bar(w, &format!("TPS: {tps:.1}")).await,
        Event::Tps(_) => Ok(()),
        Event::StatsTick => {
            let chosen = roster.stats_viewing(me.entity_id);
            if chosen.is_empty() {
                Ok(())
            } else {
                // One chat line per stat, so each one sits on its own line.
                for line in crate::stats::format(&roster.stats_now(), &chosen).split(" | ") {
                    send_system(w, line).await?;
                }
                Ok(())
            }
        }
        Event::GameMode { player, previous } if player.entity_id == me.entity_id => {
            // This client changed mode: its own abilities, then who it can now see.
            send_game_mode(w, player.gamemode).await?;
            send_mining_speed(w, me.entity_id, player.gamemode).await?;
            for other in roster.players_snapshot() {
                if other.entity_id == me.entity_id {
                    continue;
                }
                let was = visible(previous, other.gamemode);
                let now = visible(player.gamemode, other.gamemode);
                if !was && now {
                    show_player(w, &other).await?;
                } else if was && !now {
                    hide_player(w, &other).await?;
                }
            }
            send_game_mode_info(w, player.uuid, player.gamemode).await
        }
        Event::GameMode { player, previous } => {
            let was = visible(viewer, previous);
            let now = visible(viewer, player.gamemode);
            match (was, now) {
                (false, true) => show_player(w, &player).await,
                (true, false) => hide_player(w, &player).await,
                (true, true) => send_game_mode_info(w, player.uuid, player.gamemode).await,
                (false, false) => Ok(()),
            }
        }
        Event::Permissions(name) if name == me.name => {
            write_packet(w, DECLARE_COMMANDS, &command::declare(roster.level(&me.name), roster.debug_utils())).await?;
            send_op_level(w, me.entity_id, roster.level(&me.name)).await
        }
        Event::Permissions(_) => Ok(()),
        Event::Swung { entity_id, off_hand } if entity_id != me.entity_id && visible(viewer, roster.gamemode_of(entity_id)) => {
            let mut body = Writer::new();
            body.varint(entity_id);
            body.u8(if off_hand { ANIMATION_SWING_OFF } else { ANIMATION_SWING_MAIN });
            write_packet(w, ENTITY_ANIMATION, &body.into_bytes()).await
        }
        Event::Posture { entity_id, flags, skin_parts } if entity_id != me.entity_id && visible(viewer, roster.gamemode_of(entity_id)) => {
            send_metadata(w, entity_id, flags, skin_parts).await
        }
        Event::Left(p) if p.entity_id != me.entity_id && visible(viewer, p.gamemode) => hide_player(w, &p).await,
        _ => Ok(()),
    }
}

/// Sends the player's whole inventory and cursor.
/// A title for an open window, as the text-component NBT string the client expects.
fn window_title(text: &str) -> Vec<u8> {
    let mut out = Writer::new();
    out.bytes(&[0x08]); // TAG_String, unnamed
    out.u16(text.len() as u16);
    out.bytes(text.as_bytes());
    out.into_bytes()
}

/// Opens a window for a block that keeps no items, then sends its contents.
async fn send_open_temp<W: PacketWrite>(
    w: &mut W,
    roster: &Roster,
    entity_id: i32,
    kind: &windows::WindowKind,
) -> io::Result<()> {
    let mut body = Writer::new();
    body.varint(windows::TEMP_WINDOW_ID);
    body.varint(kind.window_type);
    body.bytes(&window_title(kind.title));
    write_packet(w, OPEN_WINDOW, &body.into_bytes()).await?;
    send_temp_window(w, roster, entity_id).await
}

/// Sends a temporary window's full contents.
async fn send_temp_window<W: PacketWrite>(w: &mut W, roster: &Roster, entity_id: i32) -> io::Result<()> {
    let Some((slots, state_id, cursor)) = roster.temp_window(entity_id) else {
        return Ok(());
    };
    let mut body = Writer::new();
    body.varint(windows::TEMP_WINDOW_ID);
    body.varint(state_id);
    body.varint(slots.len() as i32);
    for item in &slots {
        body.bytes(item);
    }
    body.bytes(&cursor);
    write_packet(w, WINDOW_ITEMS, &body.into_bytes()).await
}

/// Opens the crafting window for a player, then sends its contents.
async fn send_open_crafting<W: PacketWrite>(w: &mut W, roster: &Roster, entity_id: i32) -> io::Result<()> {
    let mut body = Writer::new();
    body.varint(WINDOW_CRAFTING);
    body.varint(WINDOW_TYPE_CRAFTING);
    body.bytes(&window_title("Crafting"));
    write_packet(w, OPEN_WINDOW, &body.into_bytes()).await?;
    send_crafting_window(w, roster, entity_id).await
}

/// Sends the crafting window's full contents.
async fn send_crafting_window<W: PacketWrite>(w: &mut W, roster: &Roster, entity_id: i32) -> io::Result<()> {
    let Some((slots, state_id, cursor)) = roster.crafting_window(entity_id) else {
        return Ok(());
    };
    let mut body = Writer::new();
    body.varint(WINDOW_CRAFTING);
    body.varint(state_id);
    body.varint(slots.len() as i32);
    for item in &slots {
        body.bytes(item);
    }
    body.bytes(&cursor);
    write_packet(w, WINDOW_ITEMS, &body.into_bytes()).await
}

async fn send_window_items<W: PacketWrite>(w: &mut W, p: &Player) -> io::Result<()> {
    let mut body = Writer::new();
    body.varint(0); // player inventory
    body.varint(p.state_id);
    body.varint(p.inventory.len() as i32);
    for item in &p.inventory {
        body.bytes(item);
    }
    body.bytes(&p.cursor);
    write_packet(w, WINDOW_ITEMS, &body.into_bytes()).await
}

/// Sets one slot of the player's own inventory (window 0).
async fn send_slot<W: PacketWrite>(w: &mut W, slot: i16, item: &[u8], state_id: i32) -> io::Result<()> {
    let mut body = Writer::new();
    body.varint(0); // player inventory
    body.varint(state_id);
    body.bytes(&slot.to_be_bytes());
    body.bytes(item);
    write_packet(w, SET_SLOT, &body.into_bytes()).await
}

/// Adds players to the tab list with their name, game mode, and listed flag.
async fn send_player_info<W: PacketWrite>(w: &mut W, players: &[&Player]) -> io::Result<()> {
    let mut body = Writer::new();
    body.u8(INFO_ADD_GAMEMODE_LISTED);
    body.varint(players.len() as i32);
    for p in players {
        body.uuid(&p.uuid);
        body.string(&p.name);
        // Profile properties: the skin, if the player has one.
        match &p.textures {
            Some(t) => {
                body.varint(1);
                body.string("textures");
                body.string(&t.value);
                body.bool(t.signature.is_some());
                if let Some(sig) = &t.signature {
                    body.string(sig);
                }
            }
            None => body.varint(0),
        }
        body.varint(p.gamemode as i32);
        body.bool(true); // listed
    }
    write_packet(w, PLAYER_INFO, &body.into_bytes()).await
}

async fn send_spawn<W: PacketWrite>(w: &mut W, p: &Player) -> io::Result<()> {
    let mut body = Writer::new();
    body.varint(p.entity_id);
    body.uuid(&p.uuid);
    body.varint(ENTITY_TYPE_PLAYER);
    body.f64(p.pose.x);
    body.f64(p.pose.y);
    body.f64(p.pose.z);
    body.i8(angle(p.pose.pitch));
    body.i8(angle(p.pose.yaw));
    body.i8(angle(p.pose.yaw)); // head yaw
    body.varint(0); // object data
    for _ in 0..3 {
        body.bytes(&0i16.to_be_bytes()); // no velocity
    }
    write_packet(w, SPAWN_ENTITY, &body.into_bytes()).await
}

/// Shows what a player holds and wears: main hand, off hand, and armour.
/// Equipment IDs: 0 main hand, 1 off hand, 2 feet, 3 legs, 4 chest, 5 head.
async fn send_equipment<W: PacketWrite>(w: &mut W, p: &Player) -> io::Result<()> {
    let inv = &p.inventory;
    let items: [(u8, &[u8]); 6] = [
        (0, p.main_hand()),
        (1, p.off_hand()),
        (2, &inv[roster::FEET_SLOT]),
        (3, &inv[roster::LEGS_SLOT]),
        (4, &inv[roster::CHEST_SLOT]),
        (5, &inv[roster::HEAD_SLOT]),
    ];
    let mut body = Writer::new();
    body.varint(p.entity_id);
    let last = items.len() - 1;
    for (i, (id, item)) in items.iter().enumerate() {
        // The top bit marks an entry that has another entry after it.
        let more = if i < last { 0x80 } else { 0 };
        body.u8(id | more);
        body.bytes(item);
    }
    write_packet(w, ENTITY_EQUIPMENT, &body.into_bytes()).await
}

/// Turns a player's head. Entity Teleport turns the body only.
async fn send_head_rotation<W: PacketWrite>(w: &mut W, p: &Player) -> io::Result<()> {
    let mut body = Writer::new();
    body.varint(p.entity_id);
    body.i8(angle(p.pose.yaw));
    write_packet(w, ENTITY_HEAD_ROTATION, &body.into_bytes()).await
}

async fn send_teleport<W: PacketWrite>(w: &mut W, p: &Player) -> io::Result<()> {
    let mut body = Writer::new();
    body.varint(p.entity_id);
    body.f64(p.pose.x);
    body.f64(p.pose.y);
    body.f64(p.pose.z);
    body.i8(angle(p.pose.yaw));
    body.i8(angle(p.pose.pitch));
    body.bool(p.pose.on_ground);
    write_packet(w, ENTITY_TELEPORT, &body.into_bytes()).await
}

/// Converts degrees to the protocol's angle byte: 256 steps per turn.
fn angle(degrees: f32) -> i8 {
    let turns = degrees.rem_euclid(360.0) / 360.0;
    ((turns * 256.0) as i32 & 0xFF) as u8 as i8
}

/// Packs a block position into the 64-bit form Minecraft uses.
fn pack_position(x: i32, y: i32, z: i32) -> i64 {
    ((x as i64 & 0x3FF_FFFF) << 38) | ((z as i64 & 0x3FF_FFFF) << 12) | (y as i64 & 0xFFF)
}

#[cfg(test)]
mod tests {
    #[test]
    fn section_hash_changes_only_when_the_section_does() {
        let mut world = sanctum::World::blank("t");
        let section = |w: &sanctum::World| section_hash(&w.chunk(ChunkPos { x: 0, z: 0 }).section_states(8));
        let before = section(&world);
        assert_eq!(before, section(&world));
        world.set_block(sanctum::BlockPos::new(1, 64, 1), 1);
        assert_ne!(before, section(&world));
    }

    use super::*;

    #[test]
    fn spectators_are_visible_only_to_spectators() {
        assert!(visible(1, 1));
        assert!(!visible(1, 3));
        assert!(visible(3, 3));
        assert!(visible(3, 1));
    }

    #[test]
    fn faces_step_to_the_neighbouring_block() {
        let p = BlockPos::new(0, 64, 0);
        assert_eq!(offset(p, 0), BlockPos::new(0, 63, 0));
        assert_eq!(offset(p, 1), BlockPos::new(0, 65, 0));
        assert_eq!(offset(p, 2), BlockPos::new(0, 64, -1));
        assert_eq!(offset(p, 3), BlockPos::new(0, 64, 1));
        assert_eq!(offset(p, 4), BlockPos::new(-1, 64, 0));
        assert_eq!(offset(p, 5), BlockPos::new(1, 64, 0));
    }

    #[test]
    fn position_packs_like_minecraft() {
        assert_eq!(pack_position(1, 2, 3), (1i64 << 38) | (3 << 12) | 2);
        assert_eq!(pack_position(0, -1, 0) & 0xFFF, 0xFFF);
    }

    #[test]
    fn spawn_registry_ids_resolve() {
        assert_eq!(registry_index("minecraft:dimension_type", OVERWORLD), Some(0));
        assert!(registry_index("minecraft:worldgen/biome", PLAINS).is_some());
    }

    #[test]
    fn angles_wrap_into_one_byte() {
        assert_eq!(angle(0.0), 0);
        assert_eq!(angle(90.0), 64);
        assert_eq!(angle(180.0), -128);
        assert_eq!(angle(-90.0), -64);
        assert_eq!(angle(360.0), 0);
    }

    #[test]
    fn movement_keeps_unchanged_fields() {
        let current = Pose { x: 1.0, y: 2.0, z: 3.0, yaw: 10.0, pitch: 20.0, on_ground: false };
        let mut w = Writer::new();
        w.f32(45.0);
        w.f32(5.0);
        w.bool(true);
        let pose = read_movement(SB_LOOK, &w.into_bytes(), current).unwrap().unwrap();
        assert_eq!((pose.x, pose.y, pose.z), (1.0, 2.0, 3.0));
        assert_eq!((pose.yaw, pose.pitch, pose.on_ground), (45.0, 5.0, true));
    }

    #[test]
    fn non_movement_packets_are_ignored() {
        let current = Pose { x: 0.0, y: 0.0, z: 0.0, yaw: 0.0, pitch: 0.0, on_ground: false };
        assert!(read_movement(0x05, &[], current).unwrap().is_none());
    }
}
