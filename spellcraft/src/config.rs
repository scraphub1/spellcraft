//! Server settings, read from `defaults/server.json` (or the built-in copy of it).
//!
//! There are no persistent worlds yet, so the settings live in `defaults/`.
//! Any key left out of the file keeps its built-in value.

use serde_json::Value;

/// The built-in copy of `defaults/server.json`, used when the file is not there.
const BUILT_IN: &str = include_str!("../../defaults/server.json");

/// Where the settings are read from, relative to the directory the server runs in.
pub const SETTINGS_FILE: &str = "defaults/server.json";

pub struct Config {
    pub bind: String,
    pub motd: String,
    pub max_players: u32,
    /// Chunk radius sent to each player, which the client can render up to.
    pub view_distance: i32,
    /// Chunk radius the server keeps up to date (its simulation distance).
    pub simulation_distance: i32,
    /// Packets this many bytes or more are compressed. Zero or less turns compression off.
    pub compression_threshold: i32,
    /// Chunks sent to a player on each streaming tick.
    pub stream_chunks_per_tick: usize,
    /// Milliseconds between streaming ticks.
    pub stream_interval_ms: u64,
    /// Operator levels by player name, applied when the server starts.
    pub ops: Vec<(String, u8)>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind: "0.0.0.0:25565".to_string(),
            motd: "Spellcraft".to_string(),
            max_players: 20,
            view_distance: 32,
            simulation_distance: 8,
            compression_threshold: 256,
            stream_chunks_per_tick: 16,
            stream_interval_ms: 50,
            ops: Vec::new(),
        }
    }
}

impl Config {
    /// Reads the settings file, or the built-in copy if it is missing. A file
    /// that cannot be read or parsed is reported, and the built-in copy is used.
    pub fn load() -> Self {
        match std::fs::read_to_string(SETTINGS_FILE) {
            Ok(text) => Self::from_json(&text).unwrap_or_else(|e| {
                incantation::log_error!("[spellcraft] {SETTINGS_FILE} is not valid ({e}); using built-in settings");
                Self::from_json(BUILT_IN).expect("built-in settings are valid")
            }),
            Err(_) => Self::from_json(BUILT_IN).expect("built-in settings are valid"),
        }
    }

    /// Settings from JSON text. Keys left out keep their default value.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let obj = v.as_object().ok_or("settings must be a JSON object")?;
        let mut c = Self::default();
        for (key, value) in obj {
            match key.as_str() {
                "bind" => c.bind = string(key, value)?,
                "motd" => c.motd = string(key, value)?,
                "max_players" => c.max_players = int(key, value)?.try_into().map_err(|_| "max_players out of range")?,
                "view_distance" => c.view_distance = int(key, value)?.try_into().map_err(|_| "view_distance out of range")?,
                "simulation_distance" => {
                    c.simulation_distance = int(key, value)?.try_into().map_err(|_| "simulation_distance out of range")?
                }
                "compression_threshold" => {
                    c.compression_threshold = int(key, value)?.try_into().map_err(|_| "compression_threshold out of range")?
                }
                "stream_chunks_per_tick" => {
                    c.stream_chunks_per_tick = int(key, value)?.try_into().map_err(|_| "stream_chunks_per_tick out of range")?
                }
                "stream_interval_ms" => {
                    c.stream_interval_ms = int(key, value)?.try_into().map_err(|_| "stream_interval_ms out of range")?
                }
                "ops" => {
                    let ops = value.as_object().ok_or("ops must be an object of name to level")?;
                    c.ops = ops
                        .iter()
                        .map(|(name, level)| {
                            let level = int(name, level)?;
                            let level: u8 = level.try_into().ok().filter(|l| *l <= 4).ok_or("ops levels are 0 to 4")?;
                            Ok((name.clone(), level))
                        })
                        .collect::<Result<_, String>>()?;
                }
                other => return Err(format!("unknown setting {other}")),
            }
        }
        if c.stream_chunks_per_tick == 0 {
            return Err("stream_chunks_per_tick must be at least 1".to_string());
        }
        if c.stream_interval_ms == 0 {
            return Err("stream_interval_ms must be at least 1".to_string());
        }
        Ok(c)
    }
}

fn int(key: &str, v: &Value) -> Result<i64, String> {
    v.as_i64().ok_or_else(|| format!("{key} must be a whole number"))
}

fn string(key: &str, v: &Value) -> Result<String, String> {
    v.as_str().map(str::to_string).ok_or_else(|| format!("{key} must be text"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_settings_match_the_defaults() {
        let c = Config::from_json(BUILT_IN).unwrap();
        assert_eq!(c.view_distance, 32);
        assert_eq!(c.simulation_distance, 8);
        assert_eq!(c.compression_threshold, 256);
        assert_eq!(c.stream_chunks_per_tick, 16);
        assert_eq!(c.stream_interval_ms, 50);
    }

    #[test]
    fn missing_keys_keep_their_defaults() {
        let c = Config::from_json(r#"{"stream_chunks_per_tick": 4}"#).unwrap();
        assert_eq!(c.stream_chunks_per_tick, 4);
        assert_eq!(c.view_distance, 32);
    }

    #[test]
    fn bad_settings_are_refused() {
        assert!(Config::from_json(r#"{"stream_chunks_per_tick": 0}"#).is_err());
        assert!(Config::from_json(r#"{"view_distance": "far"}"#).is_err());
        assert!(Config::from_json(r#"{"nonsense": 1}"#).is_err());
        assert!(Config::from_json(r#"{"ops": {"Steve": 9}}"#).is_err());
    }

    #[test]
    fn ops_are_read_by_name() {
        let c = Config::from_json(r#"{"ops": {"Steve": 4}}"#).unwrap();
        assert_eq!(c.ops, vec![("Steve".to_string(), 4)]);
    }
}
