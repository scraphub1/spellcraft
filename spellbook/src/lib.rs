//! spellbook: version translation for spellcraft.
//!
//! The server calls `native_for` with the protocol number from a client's
//! handshake to find the native protocol to handle it with. It calls
//! `login_success` to convert the native Login Success payload into the
//! client's layout.
//!
//! Translation is login-only for now. Configuration and play packets have
//! different IDs in later versions, and spellcraft doesn't send them yet.

/// Protocol number spellcraft implements natively (Minecraft 1.21.1).
pub const NATIVE: i32 = 767;

pub trait Translator: Send + Sync {
    /// Client protocol this translator accepts.
    fn client_protocol(&self) -> i32;
    /// Native protocol the translated packets are converted from.
    fn native_protocol(&self) -> i32 {
        NATIVE
    }
    /// Convert a native Login Success payload into this client's layout.
    fn login_success(&self, native: &[u8]) -> Vec<u8> {
        native.to_vec()
    }
}

/// Clients from 1.21.3 (768) on drop the trailing `strictErrorHandling`
/// boolean from Login Success, which is the last byte of the native payload.
pub struct NoStrictErrorHandling<const P: i32>;

impl<const P: i32> Translator for NoStrictErrorHandling<P> {
    fn client_protocol(&self) -> i32 {
        P
    }

    fn login_success(&self, native: &[u8]) -> Vec<u8> {
        match native.split_last() {
            Some((_strict, rest)) => rest.to_vec(),
            None => native.to_vec(),
        }
    }
}

/// Every client version spellbook can translate. 776 (26.2) and 777 (26.3)
/// are not here because no protocol data for them is available yet.
pub static TRANSLATORS: &[&dyn Translator] = &[
    &NoStrictErrorHandling::<768>,
    &NoStrictErrorHandling::<769>,
    &NoStrictErrorHandling::<770>,
    &NoStrictErrorHandling::<771>,
    &NoStrictErrorHandling::<772>,
    &NoStrictErrorHandling::<773>,
    &NoStrictErrorHandling::<774>,
    &NoStrictErrorHandling::<775>,
];

fn find(client_protocol: i32) -> Option<&'static dyn Translator> {
    TRANSLATORS
        .iter()
        .copied()
        .find(|t| t.client_protocol() == client_protocol)
}

/// Native protocol to handle a client with, or `None` if unsupported.
pub fn native_for(client_protocol: i32) -> Option<i32> {
    if client_protocol == NATIVE {
        return Some(NATIVE);
    }
    find(client_protocol).map(|t| t.native_protocol())
}

/// Convert a native Login Success payload for the given client version.
pub fn login_success(client_protocol: i32, native: &[u8]) -> Vec<u8> {
    match find(client_protocol) {
        Some(t) => t.login_success(native),
        None => native.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_passes_through() {
        assert_eq!(login_success(767, &[1, 2, 3]), vec![1, 2, 3]);
        assert_eq!(native_for(767), Some(767));
    }

    #[test]
    fn strips_trailing_bool_from_768_on() {
        assert_eq!(login_success(768, &[1, 2, 0]), vec![1, 2]);
        assert_eq!(login_success(775, &[9, 1]), vec![9]);
        assert_eq!(native_for(775), Some(767));
    }

    #[test]
    fn unsupported_versions_are_rejected() {
        assert_eq!(native_for(776), None);
        assert_eq!(native_for(777), None);
        assert_eq!(native_for(47), None);
    }
}
