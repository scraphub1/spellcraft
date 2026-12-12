mod config;
mod configuration;
mod registries;
mod connection;
mod armor;
mod command;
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
    let debug = std::env::args().any(|a| a == "--debugutils");
    let mut roster = roster::Roster::new(&cfg.ops);
    roster.set_debug_utils(debug);
    if debug {
        println!("[spellcraft] debug utilities enabled (--debugutils)");
    }
    let roster = Arc::new(roster);
    tokio::spawn(console(roster.clone()));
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

/// Reads commands typed into the server's console. The console runs at the
/// top operator level, and its replies go to standard output.
async fn console(roster: Arc<roster::Roster>) {
    use tokio::io::{AsyncBufReadExt, BufReader};
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        let line = line.trim().trim_start_matches('/');
        if line.is_empty() {
            continue;
        }
        for reply in command::run(&roster, command::CONSOLE, command::CONSOLE_LEVEL, line) {
            println!("{reply}");
        }
    }
}
