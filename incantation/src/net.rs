//! Wire primitives: VarInt, strings, and packet framing.
//! Packet framing is version-independent; only packet IDs and payloads differ.

use std::io;
use crate::link::{PacketRead, PacketWrite};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};

pub const MAX_PACKET_LEN: i32 = 2 * 1024 * 1024;

pub struct Packet {
    pub id: i32,
    pub data: Vec<u8>,
}

fn invalid(msg: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

/// Cursor over a packet payload.
pub struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    pub fn position(&self) -> usize {
        self.pos
    }

    fn take(&mut self, n: usize) -> io::Result<&'a [u8]> {
        let end = self
            .pos
            .checked_add(n)
            .filter(|&e| e <= self.buf.len())
            .ok_or_else(|| invalid("unexpected end of packet"))?;
        let slice = &self.buf[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    pub fn u8(&mut self) -> io::Result<u8> {
        Ok(self.take(1)?[0])
    }

    pub fn u16(&mut self) -> io::Result<u16> {
        let b = self.take(2)?;
        Ok(u16::from_be_bytes([b[0], b[1]]))
    }

    pub fn bool(&mut self) -> io::Result<bool> {
        Ok(self.u8()? != 0)
    }

    pub fn i32(&mut self) -> io::Result<i32> {
        let b = self.take(4)?;
        Ok(i32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    /// Advances over `n` bytes without reading them.
    pub fn skip(&mut self, n: usize) -> io::Result<()> {
        self.take(n).map(|_| ())
    }

    /// Everything not read yet.
    pub fn rest(&self) -> &'a [u8] {
        &self.buf[self.pos..]
    }

    pub fn f32(&mut self) -> io::Result<f32> {
        let b = self.take(4)?;
        Ok(f32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn f64(&mut self) -> io::Result<f64> {
        let b = self.take(8)?;
        Ok(f64::from_be_bytes(b.try_into().expect("take(8) returns 8 bytes")))
    }

    pub fn i64(&mut self) -> io::Result<i64> {
        let b = self.take(8)?;
        Ok(i64::from_be_bytes(b.try_into().expect("take(8) returns 8 bytes")))
    }

    pub fn varint(&mut self) -> io::Result<i32> {
        let mut value = 0i32;
        for i in 0..5 {
            let b = self.u8()?;
            value |= ((b & 0x7F) as i32) << (7 * i);
            if b & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err(invalid("VarInt too big"))
    }

    pub fn string(&mut self, max_chars: usize) -> io::Result<String> {
        let len = self.varint()?;
        if len < 0 || len as usize > max_chars * 4 {
            return Err(invalid("string too long"));
        }
        let bytes = self.take(len as usize)?;
        let s = std::str::from_utf8(bytes).map_err(|_| invalid("invalid UTF-8"))?;
        if s.chars().count() > max_chars {
            return Err(invalid("string too long"));
        }
        Ok(s.to_owned())
    }

    /// A packed block position: x and z are 26-bit, y is 12-bit, all signed.
    pub fn block_pos(&mut self) -> io::Result<(i32, i32, i32)> {
        let v = self.i64()?;
        let x = (v >> 38) as i32;
        let z = ((v << 26) >> 38) as i32;
        let y = ((v << 52) >> 52) as i32;
        Ok((x, y, z))
    }

    pub fn uuid(&mut self) -> io::Result<[u8; 16]> {
        let b = self.take(16)?;
        Ok(b.try_into().expect("take(16) returns 16 bytes"))
    }
}

/// Builder for packet payloads.
#[derive(Default)]
pub struct Writer {
    buf: Vec<u8>,
}

impl Writer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    pub fn bytes(&mut self, b: &[u8]) {
        self.buf.extend_from_slice(b);
    }

    pub fn u16(&mut self, v: u16) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }

    pub fn bool(&mut self, v: bool) {
        self.buf.push(v as u8);
    }

    pub fn u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    pub fn i8(&mut self, v: i8) {
        self.buf.push(v as u8);
    }

    pub fn i32(&mut self, v: i32) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }

    pub fn i64(&mut self, v: i64) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }

    pub fn f32(&mut self, v: f32) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }

    pub fn f64(&mut self, v: f64) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }

    pub fn varint(&mut self, mut v: i32) {
        loop {
            if v & !0x7F == 0 {
                self.buf.push(v as u8);
                return;
            }
            self.buf.push(((v & 0x7F) | 0x80) as u8);
            v = ((v as u32) >> 7) as i32;
        }
    }

    pub fn string(&mut self, s: &str) {
        self.varint(s.len() as i32);
        self.bytes(s.as_bytes());
    }

    /// A packed block position, the inverse of `Reader::block_pos`.
    pub fn block_pos(&mut self, x: i32, y: i32, z: i32) {
        let v = ((x as i64 & 0x3FF_FFFF) << 38) | ((z as i64 & 0x3FF_FFFF) << 12) | (y as i64 & 0xFFF);
        self.i64(v);
    }

    pub fn uuid(&mut self, u: &[u8; 16]) {
        self.bytes(u);
    }
}

async fn read_varint_stream<R: AsyncRead + Unpin>(r: &mut R) -> io::Result<i32> {
    let mut value = 0i32;
    for i in 0..5 {
        let b = r.read_u8().await?;
        value |= ((b & 0x7F) as i32) << (7 * i);
        if b & 0x80 == 0 {
            return Ok(value);
        }
    }
    Err(invalid("VarInt too big"))
}

/// Bytes and packets moved since start, for the server's usage stats.
pub static BYTES_IN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static BYTES_OUT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static PACKETS_OUT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Deflates a packet body as zlib, which is the format Minecraft uses.
fn deflate(body: &[u8]) -> io::Result<Vec<u8>> {
    use flate2::{write::ZlibEncoder, Compression};
    use std::io::Write;
    let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
    enc.write_all(body)?;
    enc.finish()
}

/// Inflates a zlib packet body, which must come out to `expected` bytes.
fn inflate(body: &[u8], expected: i32) -> io::Result<Vec<u8>> {
    use flate2::read::ZlibDecoder;
    use std::io::Read;
    if expected <= 0 || expected > MAX_PACKET_LEN {
        return Err(invalid("bad uncompressed length"));
    }
    let mut out = Vec::with_capacity(expected as usize);
    ZlibDecoder::new(body).take(expected as u64 + 1).read_to_end(&mut out)?;
    if out.len() != expected as usize {
        return Err(invalid("compressed packet has the wrong length"));
    }
    Ok(out)
}

pub async fn read_packet<R: PacketRead>(r: &mut R) -> io::Result<Packet> {
    let len = read_varint_stream(r).await?;
    if len <= 0 || len > MAX_PACKET_LEN {
        return Err(invalid("bad packet length"));
    }
    BYTES_IN.fetch_add(len as u64, std::sync::atomic::Ordering::Relaxed);
    let mut frame = vec![0u8; len as usize];
    r.read_exact(&mut frame).await?;
    let body = match r.compression() {
        None => frame,
        Some(_) => {
            // Compressed framing: a data length (0 means not compressed), then the body.
            let mut rd = Reader::new(&frame);
            let data_len = rd.varint()?;
            let rest = &frame[rd.position()..];
            if data_len == 0 {
                rest.to_vec()
            } else {
                inflate(rest, data_len)?
            }
        }
    };
    let mut rd = Reader::new(&body);
    let id = rd.varint()?;
    let data = body[rd.position()..].to_vec();
    Ok(Packet { id, data })
}

pub async fn write_packet<W: PacketWrite>(w: &mut W, id: i32, data: &[u8]) -> io::Result<()> {
    let mut body = Writer::new();
    body.varint(id);
    body.bytes(data);
    let body = body.into_bytes();

    let mut framed = Writer::new();
    match w.compression() {
        None => {
            framed.varint(body.len() as i32);
            framed.bytes(&body);
        }
        Some(threshold) => {
            // Compressed framing: the data length is the uncompressed size, or 0 if not deflated.
            let mut inner = Writer::new();
            if body.len() as i32 >= threshold {
                inner.varint(body.len() as i32);
                inner.bytes(&deflate(&body)?);
            } else {
                inner.varint(0);
                inner.bytes(&body);
            }
            let inner = inner.into_bytes();
            framed.varint(inner.len() as i32);
            framed.bytes(&inner);
        }
    }
    let framed = framed.into_bytes();
    BYTES_OUT.fetch_add(framed.len() as u64, std::sync::atomic::Ordering::Relaxed);
    PACKETS_OUT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    w.write_all(&framed).await?;
    w.flush().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varint_roundtrip() {
        for v in [0, 1, 127, 128, 255, 25565, i32::MAX, -1, i32::MIN] {
            let mut w = Writer::new();
            w.varint(v);
            let bytes = w.into_bytes();
            assert_eq!(Reader::new(&bytes).varint().unwrap(), v);
        }
    }

    #[test]
    fn string_roundtrip() {
        let mut w = Writer::new();
        w.string("Steve");
        let bytes = w.into_bytes();
        assert_eq!(Reader::new(&bytes).string(16).unwrap(), "Steve");
    }
}

#[cfg(test)]
mod compression_tests {
    use super::*;
    use crate::link::{Link, Threshold};

    #[tokio::test]
    async fn compressed_packets_round_trip() {
        let threshold = Threshold::new();
        let mut w = Link::new(Vec::new(), threshold.clone());
        threshold.enable(8);
        let small = vec![1u8, 2, 3];
        let big = vec![7u8; 1000];
        write_packet(&mut w, 0x10, &small).await.unwrap();
        write_packet(&mut w, 0x11, &big).await.unwrap();
        // The 1000 identical bytes deflate to a few bytes on the wire.
        assert!(w.inner.len() < 100, "wire length {}", w.inner.len());

        let mut r = Link::new(&w.inner[..], threshold);
        let a = read_packet(&mut r).await.unwrap();
        assert_eq!((a.id, a.data), (0x10, small));
        let b = read_packet(&mut r).await.unwrap();
        assert_eq!((b.id, b.data), (0x11, big));
    }
}

