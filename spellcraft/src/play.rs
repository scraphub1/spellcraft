//! Play state for protocol 767 (1.21.1): joins a player into a blank world.
//!
//! On join the server sends Login (Play), the spawn chunks, the player's
//! position, and abilities. It then sends Keep Alive every 15 seconds and
//! reads the client's replies. Client movement, chat, and everything else
//! are read and ignored, so the player can't change the world yet.

use crate::chunk;
use crate::config::Config;
use crate::registries::registry_index;
use incantation::{read_packet, write_packet, Packet, Writer};
use sanctum::{ChunkPos, World};
use std::io;
use std::time::{Duration, Instant};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc;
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

// Serverbound IDs, protocol 767.
const SERVERBOUND_TELEPORT_CONFIRM: i32 = 0x00;
const SERVERBOUND_KEEP_ALIVE: i32 = 0x18;

/// Game event 13: the client waits for chunks before showing the world.
const EVENT_LEVEL_CHUNKS_LOAD_START: u8 = 13;

const GAMEMODE_CREATIVE: i8 = 1;
const OVERWORLD: &str = "minecraft:overworld";
const PLAINS: &str = "minecraft:plains";
const PLAYER_ENTITY_ID: i32 = 1;
const TELEPORT_ID: i32 = 1;

/// Player abilities: invulnerable, flying, allow flying, creative.
const ABILITIES_HOVER: i8 = 0x0F;

const KEEP_ALIVE_EVERY: Duration = Duration::from_secs(15);
const KEEP_ALIVE_TIMEOUT: Duration = Duration::from_secs(30);

/// Joins the player and runs play until they disconnect or stop answering
/// keep-alives. `reader` is moved into a task that forwards packets.
pub async fn run<R, W>(reader: R, w: &mut W, name: &str, cfg: &Config) -> io::Result<()>
where
    R: AsyncRead + Unpin + Send + 'static,
    W: AsyncWrite + Unpin,
{
    let world = World::blank("world");
    send_join(w, &world, cfg).await?;
    println!("[spellcraft] {name} joined the world");

    let (tx, mut rx) = mpsc::channel::<Packet>(64);
    tokio::spawn(async move {
        let mut reader = reader;
        while let Ok(packet) = read_packet(&mut reader).await {
            if tx.send(packet).await.is_err() {
                break;
            }
        }
    });

    let mut ticker = interval(KEEP_ALIVE_EVERY);
    ticker.tick().await; // the first tick fires at once; start the count now
    let mut next_id: i64 = 0;
    let mut last_reply = Instant::now();

    loop {
        tokio::select! {
            _ = ticker.tick() => {
                if last_reply.elapsed() > KEEP_ALIVE_TIMEOUT {
                    println!("[spellcraft] {name} timed out");
                    break;
                }
                next_id += 1;
                let mut body = Writer::new();
                body.i64(next_id);
                write_packet(w, KEEP_ALIVE, &body.into_bytes()).await?;
            }
            packet = rx.recv() => {
                let Some(packet) = packet else {
                    println!("[spellcraft] {name} left");
                    break;
                };
                match packet.id {
                    SERVERBOUND_KEEP_ALIVE => last_reply = Instant::now(),
                    SERVERBOUND_TELEPORT_CONFIRM => {}
                    _ => {} // movement, chat, settings: read and ignored for now
                }
            }
        }
    }
    Ok(())
}

/// Sends everything a client needs before it can see the world.
async fn send_join<W: AsyncWrite + Unpin>(w: &mut W, world: &World, cfg: &Config) -> io::Result<()> {
    let overworld = registry_index("minecraft:dimension_type", OVERWORLD)
        .ok_or_else(|| io::Error::other("overworld missing from registry"))?;
    let plains = registry_index("minecraft:worldgen/biome", PLAINS)
        .ok_or_else(|| io::Error::other("plains missing from registry"))?;

    // Login (Play).
    let mut login = Writer::new();
    login.i32(PLAYER_ENTITY_ID);
    login.bool(false); // hardcore
    login.varint(1);
    login.string(OVERWORLD);
    login.varint(cfg.max_players as i32);
    login.varint(cfg.view_distance);
    login.varint(cfg.view_distance); // simulation distance
    login.bool(false); // reduced debug info
    login.bool(true); // respawn screen
    login.bool(false); // limited crafting
    // Spawn info.
    login.varint(overworld);
    login.string(OVERWORLD);
    login.i64(0); // hashed seed
    login.i8(GAMEMODE_CREATIVE);
    login.u8(0xFF); // previous gamemode: none
    login.bool(false); // debug world
    login.bool(false); // superflat
    login.bool(false); // no last death location
    login.varint(0); // portal cooldown
    login.bool(false); // enforces secure chat
    write_packet(w, LOGIN, &login.into_bytes()).await?;

    // Chunks load before the client shows the world.
    let mut event = Writer::new();
    event.u8(EVENT_LEVEL_CHUNKS_LOAD_START);
    event.f32(0.0);
    write_packet(w, GAME_STATE_CHANGE, &event.into_bytes()).await?;

    let spawn_chunk = world.spawn.chunk();
    let mut center = Writer::new();
    center.varint(spawn_chunk.x);
    center.varint(spawn_chunk.z);
    write_packet(w, UPDATE_VIEW_POSITION, &center.into_bytes()).await?;

    let radius = cfg.view_distance;
    let mut sent = 0;
    write_packet(w, CHUNK_BATCH_START, &[]).await?;
    for dz in -radius..=radius {
        for dx in -radius..=radius {
            let pos = ChunkPos { x: spawn_chunk.x + dx, z: spawn_chunk.z + dz };
            let chunk = world.chunk(pos);
            write_packet(w, MAP_CHUNK, &chunk::map_chunk(&chunk, plains)?).await?;
            write_packet(w, UPDATE_LIGHT, &chunk::update_light(&chunk)).await?;
            sent += 1;
        }
    }
    let mut batch = Writer::new();
    batch.varint(sent);
    write_packet(w, CHUNK_BATCH_FINISHED, &batch.into_bytes()).await?;

    // Spawn point and where the player stands.
    let spawn = world.spawn;
    let mut spawn_pos = Writer::new();
    spawn_pos.i64(pack_position(spawn.x, spawn.y, spawn.z));
    spawn_pos.f32(0.0);
    write_packet(w, SPAWN_POSITION, &spawn_pos.into_bytes()).await?;

    let mut pos = Writer::new();
    pos.f64(spawn.x as f64 + 0.5);
    pos.f64(spawn.y as f64);
    pos.f64(spawn.z as f64 + 0.5);
    pos.f32(0.0); // yaw
    pos.f32(0.0); // pitch
    pos.u8(0); // absolute position on every axis
    pos.varint(TELEPORT_ID);
    write_packet(w, SYNC_POSITION, &pos.into_bytes()).await?;

    let mut abilities = Writer::new();
    abilities.i8(ABILITIES_HOVER);
    abilities.f32(0.05); // flying speed
    abilities.f32(0.1); // walking speed
    write_packet(w, PLAYER_ABILITIES, &abilities.into_bytes()).await?;
    Ok(())
}

/// Packs a block position into the 64-bit form Minecraft uses.
fn pack_position(x: i32, y: i32, z: i32) -> i64 {
    ((x as i64 & 0x3FF_FFFF) << 38) | ((z as i64 & 0x3FF_FFFF) << 12) | (y as i64 & 0xFFF)
}

#[cfg(test)]
mod tests {
    use super::*;
    use incantation::Reader;

    #[test]
    fn position_packs_like_minecraft() {
        // x=1, y=2, z=3 => (1 << 38) | (3 << 12) | 2
        assert_eq!(pack_position(1, 2, 3), (1i64 << 38) | (3 << 12) | 2);
        // Negative y stays in its 12 bits.
        assert_eq!(pack_position(0, -1, 0) & 0xFFF, 0xFFF);
    }

    #[test]
    fn spawn_registry_ids_resolve() {
        assert_eq!(registry_index("minecraft:dimension_type", OVERWORLD), Some(0));
        assert!(registry_index("minecraft:worldgen/biome", PLAINS).is_some());
    }

    #[test]
    fn reader_reads_keep_alive_id() {
        let mut w = Writer::new();
        w.i64(42);
        assert_eq!(Reader::new(&w.into_bytes()).i64().unwrap(), 42);
    }
}
