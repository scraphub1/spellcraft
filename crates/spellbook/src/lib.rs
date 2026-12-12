//! spellbook: version translation for spellcraft.
//!
//! The server calls `native_for` with the protocol number from a client's
//! handshake. It gets back the native protocol to handle the client with, or
//! `None` if the version can't be handled. Translators are registered in
//! `TRANSLATORS`. A translator maps one client version onto a native version.
//! Packet translation itself is not implemented yet, so the list is empty.

/// Protocol number spellcraft implements natively.
pub const NATIVE: i32 = 767;

pub trait Translator: Send + Sync {
    /// Client protocol this translator accepts.
    fn client_protocol(&self) -> i32;
    /// Native protocol the translated packets are converted to.
    fn native_protocol(&self) -> i32 {
        NATIVE
    }
}

pub static TRANSLATORS: &[&dyn Translator] = &[];

pub fn native_for(client_protocol: i32) -> Option<i32> {
    if client_protocol == NATIVE {
        return Some(NATIVE);
    }
    TRANSLATORS
        .iter()
        .find(|t| t.client_protocol() == client_protocol)
        .map(|t| t.native_protocol())
}
