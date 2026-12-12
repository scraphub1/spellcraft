//! Version dispatch. Each supported Minecraft protocol version implements
//! `Protocol`. Connections select an implementation from the protocol number
//! sent in the handshake. Adding an older version means adding one module
//! and one entry in `SUPPORTED`.

pub mod v767;

use std::io;

pub type Uuid = [u8; 16];

pub struct LoginStart {
    pub name: String,
}

pub trait Protocol: Send + Sync {
    /// Protocol number from the handshake (e.g. 767 for 1.21).
    fn number(&self) -> i32;
    fn name(&self) -> &'static str;

    fn login_start_id(&self) -> i32;
    fn login_success_id(&self) -> i32;
    fn login_ack_id(&self) -> i32;
    fn login_disconnect_id(&self) -> i32;

    fn parse_login_start(&self, data: &[u8]) -> io::Result<LoginStart>;
    fn encode_login_success(&self, uuid: &Uuid, name: &str) -> io::Result<Vec<u8>>;
}

/// Every version the server can speak. Newest first.
pub static SUPPORTED: &[&dyn Protocol] = &[&v767::V1_21];

pub fn lookup(protocol: i32) -> Option<&'static dyn Protocol> {
    SUPPORTED.iter().copied().find(|p| p.number() == protocol)
}

/// UUID that offline-mode servers assign: MD5 of "OfflinePlayer:<name>",
/// formatted as a version 3 UUID.
pub fn offline_uuid(name: &str) -> Uuid {
    let mut b = md5::compute(format!("OfflinePlayer:{name}")).0;
    b[6] = (b[6] & 0x0f) | 0x30;
    b[8] = (b[8] & 0x3f) | 0x80;
    b
}
