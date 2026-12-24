//! Wake-on-LAN magic packets for displays that are fully off.
//!
//! Enable Wake-on-LAN on the display first (see
//! [`Platform::wake_on_lan`](crate::platform::Platform::wake_on_lan)). It
//! wakes the wired port only. Use the wired MAC address, not the Wi-Fi one.
//! After the display starts, use [`crate::Monitor::connect`] or SNMP.
//!
//! ```
//! let mac = lg_rs::wol::parse_mac("a8:23:fe:01:02:03")?;
//! let packet = lg_rs::wol::magic_packet(mac);
//! assert_eq!(&packet[..6], &[0xff; 6]);
//! assert_eq!(&packet[6..12], &mac);
//! # Ok::<(), lg_rs::Error>(())
//! ```
use crate::{Error, Result};
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};

/// Conventional destination port. Port 7 also works for most receivers.
pub const PORT: u16 = 9;

/// Six `FF` bytes followed by the MAC address sixteen times.
pub fn magic_packet(mac: [u8; 6]) -> [u8; 102] {
    let mut packet = [0xff; 102];
    for i in 1..17 {
        packet[6 * i..6 * i + 6].copy_from_slice(&mac);
    }
    packet
}

/// Parse `AA:BB:CC:DD:EE:FF`, `AA-BB-CC-DD-EE-FF` or `AABBCCDDEEFF`.
pub fn parse_mac(text: &str) -> Result<[u8; 6]> {
    let hex: String = text
        .trim()
        .chars()
        .filter(|c| !matches!(c, ':' | '-'))
        .collect();
    let separators = text.trim().len() - hex.len();
    if hex.len() != 12 || !(separators == 0 || separators == 5) {
        return Err(Error::InvalidField("mac"));
    }
    let mut mac = [0; 6];
    for (i, b) in mac.iter_mut().enumerate() {
        *b = u8::from_str_radix(
            hex.get(2 * i..2 * i + 2)
                .ok_or(Error::InvalidField("mac"))?,
            16,
        )
        .map_err(|_| Error::InvalidField("mac"))?;
    }
    Ok(mac)
}

/// Send one magic packet to `target`, for example the subnet broadcast
/// address and [`PORT`]. Routers usually drop broadcasts between subnets.
/// Send from a host on the display's subnet or use a directed broadcast
/// your network forwards.
pub fn wake(mac: [u8; 6], target: SocketAddr) -> Result<()> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    socket.set_broadcast(true)?;
    socket.send_to(&magic_packet(mac), target)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet() {
        let mac = [1, 2, 3, 4, 5, 6];
        let p = magic_packet(mac);
        assert_eq!(p.len(), 102);
        assert!(p[..6].iter().all(|&b| b == 0xff));
        assert!(p[6..].chunks(6).all(|c| c == mac));
    }

    #[test]
    fn mac() {
        for good in [
            "01:02:03:0a:0B:ff",
            "01-02-03-0A-0B-FF",
            "0102030a0bFF",
            " 01:02:03:0a:0b:ff ",
        ] {
            assert_eq!(parse_mac(good).unwrap(), [1, 2, 3, 10, 11, 255], "{good}");
        }
        for bad in [
            "",
            "01:02:03:04:05",
            "01:02:03:04:05:06:07",
            "0g:02:03:04:05:06",
            "01:0203:04:05:06",
            "é1:02:03:04:05:0",
        ] {
            assert!(parse_mac(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn loopback() {
        let rx = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        wake([9; 6], rx.local_addr().unwrap()).unwrap();
        let mut buf = [0; 200];
        let n = rx.recv(&mut buf).unwrap();
        assert_eq!(&buf[..n], &magic_packet([9; 6]));
    }
}
