# Spellcraft

A Minecraft server written in Rust. One binary, one port.

## Crates

- `incantation/`: shared wire code (VarInt, framing, handshake).
- `spellbook/`: version-specific login packets. Reads Login Start and writes Login Success, disconnects, and acknowledgements for every supported version.
- `summoner/`: login decisions. Offline mode now, with online mode and skins planned. Username rules and UUIDs live here.
- `spellcraft/`: the server. Listens on 25565 and handles all clients.

## Run

    cargo run -p spellcraft

Connect in the Minecraft client to `localhost:25565`. Offline mode only.

## Status

- [x] Single listener, shared wire code
- [x] Status ping for any client version
- [x] Offline-mode login, with translation to 26.x clients (summoner, spellbook)
- [ ] Online mode (Mojang authentication)
- [ ] Skins
- [ ] Translators in spellbook for other versions
- [ ] Configuration and play states
- [ ] Player tracking and visibility
