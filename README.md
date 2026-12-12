# Spellcraft

A Minecraft protocol server written in Rust.

## Status

- [x] VarInt and packet framing
- [x] Status ping (server list)
- [x] Offline-mode login (1.21)
- [ ] Configuration state
- [ ] Play state (flat world, movement, chat)
- [ ] Compression and encryption
- [ ] Additional protocol versions

## Design

Each Minecraft protocol version lives in `src/protocol/` as a module that
implements the `Protocol` trait. The handshake's protocol number selects the
implementation. Packet IDs and layouts that change between versions belong in
that version's module, not in shared code.

## Run

    cargo run

Then add `localhost:25565` in the Minecraft client. Offline mode only: the
server does not authenticate players.
