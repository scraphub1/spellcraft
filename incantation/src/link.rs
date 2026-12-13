//! The two halves of a connection, with the compression threshold they share.
//!
//! Compression is switched on once, by the server's Set Compression packet.
//! The reader and writer share one threshold, so both switch at that point.

use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

/// Threshold value meaning compression is off.
const OFF: i32 = -1;

/// A threshold shared by a connection's reader and writer.
#[derive(Clone)]
pub struct Threshold(Arc<AtomicI32>);

impl Threshold {
    pub fn new() -> Self {
        Self(Arc::new(AtomicI32::new(OFF)))
    }

    /// The threshold, or `None` while compression is off.
    pub fn get(&self) -> Option<i32> {
        match self.0.load(Ordering::Relaxed) {
            OFF => None,
            t => Some(t),
        }
    }

    /// Turns compression on: packets of at least `threshold` bytes are deflated.
    pub fn enable(&self, threshold: i32) {
        self.0.store(threshold, Ordering::Relaxed);
    }
}

/// One half of a connection, with its threshold.
pub struct Link<T> {
    pub inner: T,
    pub threshold: Threshold,
}

impl<T> Link<T> {
    pub fn new(inner: T, threshold: Threshold) -> Self {
        Self { inner, threshold }
    }
}

impl<T: AsyncRead + Unpin> AsyncRead for Link<T> {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_read(cx, buf)
    }
}

impl<T: AsyncWrite + Unpin> AsyncWrite for Link<T> {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.inner).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}

/// A stream that can read packets: any async reader, with its compression state.
pub trait PacketRead: AsyncRead + Unpin {
    /// The compression threshold, or `None` while compression is off.
    fn compression(&self) -> Option<i32> {
        None
    }
}

/// A stream that can write packets: any async writer, with its compression state.
pub trait PacketWrite: AsyncWrite + Unpin {
    /// The compression threshold, or `None` while compression is off.
    fn compression(&self) -> Option<i32> {
        None
    }

    /// Turns compression on for this connection, both ways. Called once, after
    /// the Set Compression packet has been sent.
    fn enable_compression(&self, _threshold: i32) {}
}

impl<T: AsyncRead + Unpin> PacketRead for Link<T> {
    fn compression(&self) -> Option<i32> {
        self.threshold.get()
    }
}

impl<T: AsyncWrite + Unpin> PacketWrite for Link<T> {
    fn compression(&self) -> Option<i32> {
        self.threshold.get()
    }

    fn enable_compression(&self, threshold: i32) {
        self.threshold.enable(threshold);
    }
}

impl PacketWrite for Vec<u8> {}

impl<T: AsyncRead + Unpin> PacketRead for tokio::io::BufReader<T> {}

impl<'a> PacketRead for &'a [u8] {}
