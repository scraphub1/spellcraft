/// Server settings. Later this will be loaded from a file.
pub struct Config {
    pub bind: String,
    pub motd: String,
    pub max_players: u32,
    /// Chunk radius sent to each player, which the client can render up to.
    pub view_distance: i32,
    /// Chunk radius the server keeps up to date (its simulation distance).
    pub simulation_distance: i32,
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
            ops: Vec::new(),
        }
    }
}
