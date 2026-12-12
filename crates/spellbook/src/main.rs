//! spellbook: a translating proxy in front of spellcraft.
//!
//! Clients connect here with any protocol version. Status requests are
//! forwarded as-is. Login is forwarded only for the backend's own protocol
//! until a translator exists for the client's version. Translators go in
//! `translate_login`.

use spell_proto::{read_packet, write_packet, Handshake};
use std::io;
use std::sync::Arc;
use tokio::io::copy_bidirectional;
use tokio::net::{TcpListener, TcpStream};

/// Protocol number spellcraft speaks natively.
const BACKEND_PROTOCOL: i32 = 767;

#[tokio::main]
async fn main() -> io::Result<()> {
    let listen = std::env::var("SPELLBOOK_LISTEN").unwrap_or_else(|_| "0.0.0.0:25565".into());
    let backend = Arc::new(std::env::var("SPELLBOOK_BACKEND").unwrap_or_else(|_| "127.0.0.1:25575".into()));

    let listener = TcpListener::bind(&listen).await?;
    println!("spellbook on {listen} -> spellcraft at {backend}");

    loop {
        let (client, addr) = match listener.accept().await {
            Ok(pair) => pair,
            Err(e) => {
                eprintln!("accept failed: {e}");
                continue;
            }
        };
        let backend = backend.clone();
        tokio::spawn(async move {
            if let Err(e) = handle(client, &backend).await {
                eprintln!("{addr}: {e}");
            }
        });
    }
}

async fn handle(mut client: TcpStream, backend_addr: &str) -> io::Result<()> {
    // Read the handshake directly from the socket so no bytes after it are
    // buffered. Everything after this point is forwarded byte-for-byte.
    let packet = read_packet(&mut client).await?;
    if packet.id != 0x00 {
        return Ok(());
    }
    let hs = Handshake::parse(&packet.data)?;

    if hs.next_state == 2 && !translate_login(hs.protocol) {
        eprintln!("login with protocol {} has no translator yet", hs.protocol);
        return Ok(());
    }

    let mut backend = TcpStream::connect(backend_addr).await?;
    // Forward the handshake unchanged. spellcraft echoes unknown versions in
    // the status response, so the server list works for any client version.
    write_packet(&mut backend, 0x00, &packet.data).await?;
    copy_bidirectional(&mut client, &mut backend).await?;
    Ok(())
}

/// Returns true if this client protocol can log in through the proxy.
fn translate_login(protocol: i32) -> bool {
    protocol == BACKEND_PROTOCOL
}
