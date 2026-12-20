//! Nonuniform payloads shared by the two signage generations.
use super::*;
use std::net::Ipv4Addr;

pub(super) fn text(s: &str) -> Result<String> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_graphic() || b == b' ') {
        return Err(Error::InvalidReply);
    }
    Ok(s.to_owned())
}
pub(super) fn number(s: &str) -> Result<u64> {
    if !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Error::InvalidReply);
    }
    u64::from_str_radix(s, 16).map_err(|_| Error::InvalidReply)
}
pub(super) fn list(s: &str) -> Result<Vec<u8>> {
    if s.is_empty() || !s.len().is_multiple_of(2) {
        return Err(Error::InvalidReply);
    }
    (0..s.len())
        .step_by(2)
        .map(|i| byte(&s[i..i + 2]))
        .collect()
}

/// Wired network configuration, LG Digital Signage webOS 3.2 p.69 and 4.0 LED p.76.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpMode {
    Auto,
    Manual {
        address: Ipv4Addr,
        mask: Ipv4Addr,
        gateway: Ipv4Addr,
    },
}
pub(super) fn ip(address: Ipv4Addr) -> String {
    let [a, b, c, d] = address.octets();
    format!("{a:03}{b:03}{c:03}{d:03}")
}
pub(super) fn parse_ip(s: &str) -> Result<Ipv4Addr> {
    if s.len() != 12 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::InvalidReply);
    }
    let octet = |i: usize| s[i..i + 3].parse::<u8>().map_err(|_| Error::InvalidReply);
    Ok(Ipv4Addr::new(octet(0)?, octet(3)?, octet(6)?, octet(9)?))
}
impl IpMode {
    pub(super) fn encode(self) -> String {
        match self {
            Self::Auto => "00".into(),
            Self::Manual {
                address,
                mask,
                gateway,
            } => format!("01 {} {} {}", ip(address), ip(mask), ip(gateway)),
        }
    }
    pub(super) fn parse(s: &str) -> Result<Self> {
        match s {
            "00" => Ok(Self::Auto),
            s if s.len() == 38 && s.starts_with("01") => Ok(Self::Manual {
                address: parse_ip(&s[2..14])?,
                mask: parse_ip(&s[14..26])?,
                gateway: parse_ip(&s[26..])?,
            }),
            _ => Err(Error::InvalidReply),
        }
    }
}
/// One-based schedule slot (webOS 3.2 pp.72–75, 4.0 LED pp.78–85).
#[derive(Clone, Copy)]
pub struct Slot(pub u8);
impl Slot {
    pub(super) fn index(self, max: u8) -> Result<u8> {
        if !(1..=max).contains(&self.0) {
            return Err(Error::InvalidField("slot"));
        }
        Ok(self.0)
    }
}
/// E0 deletes all entries. E1 through E7 delete individual slots.
pub enum Delete {
    All,
    One(Slot),
}
impl Delete {
    pub(super) fn code(self, max: u8) -> Result<u8> {
        Ok(0xe0
            + match self {
                Self::All => 0,
                Self::One(slot) => slot.index(max)?,
            })
    }
}
pub(super) fn pin<const N: usize>(old: [u8; N], new: [u8; N], max: u16) -> Result<Request<()>> {
    let digits = |values: [u8; N]| {
        values
            .into_iter()
            .map(|d| char::from_digit(d.into(), 10).ok_or(Error::InvalidField("digit")))
            .collect::<Result<String>>()
    };
    let sep = if N == 6 { " " } else { "" };
    let data = format!("{}{sep}{}", digits(old)?, digits(new)?);
    Ok(Request::new("sn A7", data, |_| Ok(()), true, max))
}

/// Current wired settings in LG Digital Signage webOS 3.2 p.69 and 4.0 LED p.76,
/// Network Settings, sn 82 FF. Each field consists of four three-digit octets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WiredNetwork {
    pub address: Ipv4Addr,
    pub mask: Ipv4Addr,
    pub gateway: Ipv4Addr,
    pub dns: Ipv4Addr,
}

impl WiredNetwork {
    pub(super) fn parse(s: &str) -> Result<Self> {
        if !s.is_ascii() {
            return Err(Error::InvalidReply);
        }
        let (address, mask, gateway, dns) = if s.len() == 48 {
            (&s[..12], &s[12..24], &s[24..36], &s[36..])
        } else {
            let mut fields = s.split(' ');
            let [Some(a), Some(m), Some(g), Some(d), None] = std::array::from_fn(|_| fields.next())
            else {
                return Err(Error::InvalidReply);
            };
            (a, m, g, d)
        };
        Ok(Self {
            address: parse_ip(address)?,
            mask: parse_ip(mask)?,
            gateway: parse_ip(gateway)?,
            dns: parse_ip(dns)?,
        })
    }
}
