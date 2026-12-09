//! Linux batched UDP receive. No GRO: each completed message is one original
//! datagram, with its source address, length, and ordering preserved.
use std::{
    io,
    net::{Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6},
    os::fd::AsRawFd,
};

const BATCH: usize = 16;
const MAX_BATCH: usize = 64;
// Match the old 64 KiB recv_from buffer, including malformed/oversized input.
const SLOT: usize = 65536;

pub struct RxBatch {
    bytes: Vec<u8>,
    addrs: Vec<libc::sockaddr_storage>,
    iovs: Vec<libc::iovec>,
    msgs: Vec<libc::mmsghdr>,
}

impl RxBatch {
    pub fn new() -> Self {
        let n=std::env::var("TIDE_RX_WIDTH").ok().map(|v|v.parse::<usize>()
            .expect("TIDE_RX_WIDTH integer")).unwrap_or(BATCH);
        Self::with_width(n)
    }

    fn with_width(n:usize)->Self {
        assert!((1..=MAX_BATCH).contains(&n),"TIDE_RX_WIDTH must be 1..=64");
        Self {
            bytes: vec![0; n * SLOT],
            // These C descriptor types consist solely of scalars and pointers.
            addrs: (0..n).map(|_| unsafe { std::mem::zeroed() }).collect(),
            iovs: (0..n).map(|_| unsafe { std::mem::zeroed() }).collect(),
            msgs: (0..n).map(|_| unsafe { std::mem::zeroed() }).collect(),
        }
    }

    pub fn receive(&mut self, sock: &impl AsRawFd) -> io::Result<usize> {
        // All backing allocations stay fixed for the duration of the syscall.
        // Each entry references a separate, non-overlapping writable buffer.
        let n=self.msgs.len();
        for i in 0..n {
            self.iovs[i] = libc::iovec {
                iov_base: self.bytes[i * SLOT..(i + 1) * SLOT].as_mut_ptr().cast(),
                iov_len: SLOT,
            };
            let mut hdr: libc::msghdr = unsafe { std::mem::zeroed() };
            hdr.msg_name = (&mut self.addrs[i] as *mut libc::sockaddr_storage).cast();
            hdr.msg_namelen = std::mem::size_of::<libc::sockaddr_storage>() as _;
            hdr.msg_iov = &mut self.iovs[i];
            hdr.msg_iovlen = 1;
            self.msgs[i] = libc::mmsghdr { msg_hdr: hdr, msg_len: 0 };
        }
        // SAFETY: descriptors and referenced storage remain live, unique and
        // writable until the synchronous syscall completes; no timeout pointer.
        let n = unsafe {
            libc::recvmmsg(sock.as_raw_fd(), self.msgs.as_mut_ptr(), n as _,
                libc::MSG_DONTWAIT, std::ptr::null_mut())
        };
        if n < 0 { Err(io::Error::last_os_error()) } else { Ok(n as usize) }
    }

    // Only indices returned by the most recent receive may be passed here.
    pub fn packet(&self, i: usize) -> Option<(&[u8], SocketAddr)> {
        let m = self.msgs.get(i)?;
        if m.msg_hdr.msg_flags & libc::MSG_TRUNC != 0 { return None; }
        let len = m.msg_len as usize;
        if len > SLOT { return None; }
        let addr = decode_addr(&self.addrs[i], m.msg_hdr.msg_namelen)?;
        Some((&self.bytes[i * SLOT..i * SLOT + len], addr))
    }
}

fn decode_addr(storage: &libc::sockaddr_storage, len: libc::socklen_t) -> Option<SocketAddr> {
    let len = len as usize;
    match storage.ss_family as libc::c_int {
        libc::AF_INET if len >= std::mem::size_of::<libc::sockaddr_in>() => {
            // SAFETY: sockaddr_storage has sufficient size/alignment; family
            // and kernel-reported length identify a fully initialized IPv4 address.
            let a = unsafe { &*(storage as *const _ as *const libc::sockaddr_in) };
            Some(SocketAddr::V4(SocketAddrV4::new(
                Ipv4Addr::from(a.sin_addr.s_addr.to_ne_bytes()),
                u16::from_be(a.sin_port),
            )))
        }
        libc::AF_INET6 if len >= std::mem::size_of::<libc::sockaddr_in6>() => {
            // SAFETY: the corresponding IPv6 family and length checks hold.
            let a = unsafe { &*(storage as *const _ as *const libc::sockaddr_in6) };
            Some(SocketAddr::V6(SocketAddrV6::new(
                Ipv6Addr::from(a.sin6_addr.s6_addr),
                u16::from_be(a.sin6_port), u32::from_be(a.sin6_flowinfo),
                a.sin6_scope_id,
            )))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{net::UdpSocket, time::{Duration, Instant}};

    #[test]
    fn loopback_preserves_packet_boundaries_and_addresses() {
        let rx = UdpSocket::bind("127.0.0.1:0").unwrap();
        rx.set_nonblocking(true).unwrap();
        let tx = UdpSocket::bind("127.0.0.1:0").unwrap();
        let source = tx.local_addr().unwrap();
        let payloads: Vec<_> = (0..BATCH + 1).map(|i|
            vec![i as u8; match i { 0 => 0, 1 => 1400, 2 => 5000, _ => i * 9 }]
        ).collect();
        for p in &payloads { assert_eq!(tx.send_to(p, rx.local_addr().unwrap()).unwrap(), p.len()); }
        let mut batch = RxBatch::with_width(BATCH);
        let mut at = 0;
        let until = Instant::now() + Duration::from_secs(2);
        while at < payloads.len() {
            assert!(Instant::now() < until, "receive timeout");
            match batch.receive(&rx) {
                Ok(n) => for i in 0..n {
                    let (bytes, addr) = batch.packet(i).unwrap();
                    assert_eq!(addr, source);
                    assert_eq!(bytes, payloads[at].as_slice());
                    at += 1;
                },
                Err(e) if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::Interrupted => {
                    std::thread::yield_now();
                }
                Err(e) => panic!("{e}"),
            }
        }
        assert_eq!(batch.receive(&rx).unwrap_err().kind(), io::ErrorKind::WouldBlock);
    }
}
