//! The networks this device is on, like Wi-Fi, a cable and its own hotspot at the same time.
//!
//! Rust's standard library can't list them, so this asks the system directly. It works the same
//! way on macOS, Linux and Android. Windows has other names for all of it, and for now only knows
//! the one network it would use by itself. All the unsafe code for finding devices is in this file.

pub(super) use system::{ask_on, own_addresses};

#[cfg(unix)]
mod system {
    use std::ffi::{c_char, c_int, c_uint, c_void};
    use std::io;
    use std::net::{Ipv4Addr, UdpSocket};
    use std::os::fd::AsRawFd;

    const IS_UP: c_uint = 0x1;
    const IS_LOOPBACK: c_uint = 0x8;
    const IPV4: u16 = 2;
    const IP: c_int = 0;

    // The same things have different numbers on Apple's systems.
    #[cfg(target_vendor = "apple")]
    const CAN_MULTICAST: c_uint = 0x8000;
    #[cfg(not(target_vendor = "apple"))]
    const CAN_MULTICAST: c_uint = 0x1000;
    #[cfg(target_vendor = "apple")]
    const MULTICAST_NETWORK: c_int = 9;
    #[cfg(not(target_vendor = "apple"))]
    const MULTICAST_NETWORK: c_int = 32;

    /// The start of the system's `struct ifaddrs`. There's more after it that we don't need.
    #[repr(C)]
    struct Entry {
        next: *const Entry,
        _name: *const c_char,
        flags: c_uint,
        address: *const Address,
    }

    /// The start of the system's `struct sockaddr_in`.
    #[repr(C)]
    struct Address {
        family: [u8; 2],
        _port: u16,
        ip: [u8; 4],
    }

    /// Apple's systems put a length in the first byte.
    fn read_family(bytes: [u8; 2]) -> u16 {
        if cfg!(target_vendor = "apple") {
            bytes[1].into()
        } else {
            u16::from_ne_bytes(bytes)
        }
    }

    unsafe extern "C" {
        fn getifaddrs(list: *mut *const Entry) -> c_int;
        fn freeifaddrs(list: *const Entry);
        fn setsockopt(
            socket: c_int,
            level: c_int,
            name: c_int,
            value: *const c_void,
            length: c_uint,
        ) -> c_int;
    }

    /// This device's own address on each network that can carry a question to everyone.
    pub fn own_addresses() -> io::Result<Vec<Ipv4Addr>> {
        let mut first = std::ptr::null();
        // SAFETY: the system fills in `first`, and says if it couldn't.
        if unsafe { getifaddrs(&mut first) } != 0 {
            return Err(io::Error::last_os_error());
        }
        let mut found = Vec::new();
        let mut next = first;
        // SAFETY: every entry is valid until `freeifaddrs`, and the last one points to null. An
        // address can be missing, and is only read as IPv4 after checking that it is.
        unsafe {
            while let Some(entry) = next.as_ref() {
                next = entry.next;
                let is_usable =
                    entry.flags & (IS_UP | IS_LOOPBACK | CAN_MULTICAST) == IS_UP | CAN_MULTICAST;
                if !is_usable || entry.address.is_null() {
                    continue;
                }
                let family = (&raw const (*entry.address).family).read();
                if read_family(family) == IPV4 {
                    let ip = Ipv4Addr::from((&raw const (*entry.address).ip).read());
                    if !found.contains(&ip) {
                        found.push(ip);
                    }
                }
            }
            freeifaddrs(first);
        }
        Ok(found)
    }

    /// Sends what comes next to everyone on the network where this device is `own_address`. With
    /// `UNSPECIFIED`, the system picks the network.
    pub fn ask_on(socket: &UdpSocket, own_address: Ipv4Addr) -> io::Result<()> {
        let ip = own_address.octets();
        // SAFETY: `ip` is the four bytes that this option takes, and outlives the call.
        let result = unsafe {
            setsockopt(
                socket.as_raw_fd(),
                IP,
                MULTICAST_NETWORK,
                ip.as_ptr().cast(),
                ip.len() as c_uint,
            )
        };
        if result == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }
}

/// Windows. Its sockets aren't numbers of the same kind, and its list of networks is a much
/// bigger thing to read, so this takes the short way: the one network the system would pick for
/// reaching other devices. A computer on a cable and on Wi-Fi at once only looks on that one.
#[cfg(windows)]
mod system {
    use std::ffi::{c_char, c_int};
    use std::io;
    use std::net::{IpAddr, Ipv4Addr, UdpSocket};
    use std::os::windows::io::AsRawSocket;

    /// `IPPROTO_IP` and `IP_MULTICAST_IF`, from `ws2ipdef.h`.
    const IP: c_int = 0;
    const MULTICAST_NETWORK: c_int = 9;

    #[link(name = "ws2_32")]
    unsafe extern "system" {
        fn setsockopt(
            socket: usize,
            level: c_int,
            name: c_int,
            value: *const c_char,
            length: c_int,
        ) -> c_int;
    }

    /// This device's own address on the network it would use by itself.
    pub fn own_addresses() -> io::Result<Vec<Ipv4Addr>> {
        Ok(match super::super::local_address() {
            Ok(IpAddr::V4(ip)) if !ip.is_loopback() => vec![ip],
            _ => Vec::new(),
        })
    }

    /// Sends what comes next to everyone on the network where this device is `own_address`.
    /// With `UNSPECIFIED`, the system picks the network.
    pub fn ask_on(socket: &UdpSocket, own_address: Ipv4Addr) -> io::Result<()> {
        let ip = own_address.octets();
        // SAFETY: the socket is open for as long as it's borrowed, and `ip` is the four bytes
        // that this option takes and outlives the call.
        let result = unsafe {
            setsockopt(
                socket.as_raw_socket() as usize,
                IP,
                MULTICAST_NETWORK,
                ip.as_ptr().cast(),
                ip.len() as c_int,
            )
        };
        if result == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, UdpSocket};

    use super::*;

    #[test]
    fn lists_real_networks() {
        let found = own_addresses().unwrap();
        assert!(found.iter().all(|ip| !ip.is_loopback()), "{found:?}");
        // A computer without any network has nothing to list.
        if let Ok(std::net::IpAddr::V4(main)) = super::super::local_address() {
            assert!(found.contains(&main), "{main} isn't in {found:?}");
        }
    }

    #[test]
    fn a_network_can_be_chosen() {
        let socket = UdpSocket::bind(("0.0.0.0", 0)).unwrap();
        for own_address in own_addresses().unwrap() {
            ask_on(&socket, own_address).unwrap();
        }
        ask_on(&socket, Ipv4Addr::UNSPECIFIED).unwrap();
        // An address that isn't ours. The system noticing proves that it understood the question.
        assert!(ask_on(&socket, Ipv4Addr::new(192, 0, 2, 77)).is_err());
    }
}
