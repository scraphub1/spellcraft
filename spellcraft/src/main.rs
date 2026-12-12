mod config;
mod configuration;
mod registries;
mod connection;
mod armor;
mod blocks;
mod chunk;
mod play;
mod roster;
mod slot;

use config::Config;
use std::io;
use std::sync::Arc;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> io::Result<()> {
    let cfg = Arc::new(Config::default());
    let roster = Arc::new(roster::Roster::new());
    println!("[spellbook] joinable protocols: {}", spellbook::joinable_summary());
    let listener = TcpListener::bind(&cfg.bind).await?;
    println!("spellcraft listening on {}", cfg.bind);

    loop {
        let (stream, addr) = match listener.accept().await {
            Ok(pair) => pair,
            Err(e) => {
                eprintln!("accept failed: {e}");
                continue;
            }
        };
        let cfg = cfg.clone();
        let roster = roster.clone();
        tokio::spawn(async move {
            match connection::handle(stream, cfg, roster).await {
                Ok(()) => {}
                // Clients that close early (status probes, scanners) are normal.
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {}
                Err(e) => eprintln!("{addr}: {e}"),
            }
        });
    }
}
