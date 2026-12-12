# Spellcraft

A Minecraft server written in Rust. One binary, one port.

## Crates

- `incantation/`: shared wire code (VarInt, framing, handshake).
- `spellbook/`: version translation. Maps client protocol numbers to native ones.
- `spellcraft/`: the server. Listens on 25565 and handles all clients.

## Run

    cargo run -p spellcraft

Connect in the Minecraft client to `localhost:25565`. Offline mode only.

## Status

- [x] Single listener, shared wire code
- [x] Status ping for any client version
- [x] Offline-mode login on protocol 767 (1.21)
- [ ] Translators in spellbook for other versions
- [ ] Configuration and play states
- [ ] Player tracking and visibility
