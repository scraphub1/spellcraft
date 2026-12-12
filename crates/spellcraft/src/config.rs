/// Server settings. Later this will be loaded from a file.
pub struct Config {
    pub bind: String,
    pub motd: String,
    pub max_players: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind: "127.0.0.1:25575".to_string(),
            motd: "Spellcraft".to_string(),
            max_players: 20,
        }
    }
}
