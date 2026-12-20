//! [LG LN766A/F Commercial Mode Setup Guide 206-4392](https://media.us.lg.com/m/398e0051cb0651f0/original/206-4392_LN766A_F_Comm_Mode_Setup_Rev_B.pdf), TLT communication parameters.
use super::*;
const MAX_ID: u16 = 1000;
macro_rules! source {
    () => {
        "LG LN766A/F Commercial Mode Setup Guide 206-4392"
    };
}
/// No serial rate specified for LAN TLT. Zero denotes inapplicable.
pub const BAUD: u32 = 0;
const UNSUPPORTED: bool = false;
fn omit_address(_: &str) -> bool {
    false
}
fn fixed_address(_: &str) -> bool {
    false
}
records! {
    138 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    138 rw Aspect "kc" "FF" { value: 0x01|0x02|4|6|9 } "01";
    138 rw ScreenMute "kd" "FF" { value: 0x00..=0x01|0x10 } "01";
    139 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    139 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    139 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    139 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    139 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    139 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    139 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    139 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    139 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    140 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    140 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    140 wo Equalizer "jv" "FF" { value: 0x00..=0x14|0x20..=0x34|0x40..=0x54|0x60..=0x74|0x80..=0x94 } "14";
    141 rw ChannelAdd "mb" "FF" { value: 0x00..=0x01 } "01";
    141 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    140 wo Tune "ma" "FF" {physical:0..=135,major_high:0..=39,major_low:0..=255,minor_high:0..=3,minor_low:0..=255,source:0..=6|0x22..=0x26|0x43..=0x46|0x63..=0x66} "00 00 1E 00 03 22" where |v:&Tune| {
    let physical=match v.source {
    0|2=>(2..=69).contains(&v.physical),
    1=>(1..=125).contains(&v.physical),
    3..=6|0x43..=0x46=>(1..=135).contains(&v.physical),
    _=>v.physical==0};
    physical && (v.source<2 || ((1..=9999).contains(&u16::from_be_bytes([v.major_high,v.major_low])) && u16::from_be_bytes([v.minor_high,v.minor_low])<=999))
    };
    141 rw Input "xb" "FF" {value:0..=2|0x10|0x11|0x20|0x21|0x40|0x41|0x60|0x90..=0x93} "02";
    141 wo BlockAtsc "md" "FF" { physical: 0x00..=0xFF, major_high: 0x00..=0x27, major_low: 0x00..=0xFF, minor_high: 0x00..=0x27, minor_low: 0x00..=0xFF, source: 0x02|0x06|0x0B, block: 0x00..=0x01 } "12 00 12 00 02 06 01" where |v:&BlockAtsc| u16::from_be_bytes([v.major_high,v.major_low])<=9999 && u16::from_be_bytes([v.minor_high,v.minor_low])<=999 && match v.source {2=>(2..=69).contains(&v.physical),_=>(1..=135).contains(&v.physical)};
    143 wo Key "mc" "FF" {code:0x10..=0x19|0x00|0xC0|0x01|0xC1|0x02|0xC2|0x03|0xC3|0x06|0x8E|0x07|0x8F|0x40|0xB0|0x41|0xB1|0x08|0xBA|0xC4|0xAA|0xC5|0xAB|0x09|0x7C|0x7E|0x28|0xDC|0x39|0x60|0x43|0x61|0x44|0x63|0x0A|0x71|0x0B|0x72|0x0C|0x79|0x0E|0x91|0x1A|0xCE|0x4C|0xCC|0x5B|0xE9|0xD6|0xDA|0x5A|0xBF|0xD0|0xD4|0xD5|0xE8} "0C";
}

/// Installer Menu 030 EXTCTL/ACKMASK, 206-4392 p.67. Settings are entered on the TV.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExternalControl {
    pub mpi: bool,
    pub lan_tlt: bool,
    pub ack_mask: bool,
}
impl ExternalControl {
    /// Resolve installer item 030 for CPU-CTV (true) or CPU-FTG / CPU-P:C (false).
    pub fn from_menu(value: u8, cpu_ctv: bool) -> Result<Self> {
        let (mpi, lan_tlt) = match value {
            0 | 1 => (cpu_ctv, cpu_ctv),
            2 | 3 => (true, false),
            6 | 7 => (false, true),
            _ => return Err(Error::InvalidField("EXTCTL/ACKMASK")),
        };
        Ok(Self {
            mpi,
            lan_tlt,
            ack_mask: value % 2 == 1,
        })
    }
}

/// Run TLT through a caller-established LAN stream. LG 206-4392 pp.7,136–137
/// refers installers to LG for network setup. No port or handshake is assumed.
pub fn lan<T: crate::Transport>(
    stream: T,
    id: u16,
    menu: ExternalControl,
) -> Result<crate::Monitor<T>> {
    if !menu.lan_tlt {
        return Err(Error::Unsupported);
    }
    crate::Monitor::addressed(stream, id)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn installer() {
        // 206-4392 pp.67,137,141 and US770H 206-4356 pp.113,115.
        for value in [0, 1, 2, 3, 6, 7] {
            for ctv in [true, false] {
                let m = ExternalControl::from_menu(value, ctv).unwrap();
                assert_eq!(m.lan_tlt, value >= 6 || (ctv && value <= 1));
                assert_eq!(m.mpi, matches!(value, 2 | 3) || (ctv && value <= 1));
                assert_eq!(m.ack_mask, value % 2 == 1);
                assert_eq!(
                    lan(std::io::Cursor::new(Vec::<u8>::new()), 1000, m).is_ok(),
                    m.lan_tlt
                );
            }
        }
        assert!(ExternalControl::from_menu(4, true).is_err());
        assert_eq!(
            Input { value: 2 }.write().unwrap().encode(1000).unwrap(),
            b"xb 3E8 02\r"
        );
        assert!(Aspect { value: 12 }.write().is_err());
        let cinema = us770::Aspect { value: 12 }.write().unwrap();
        assert!(cinema.encode(100).is_err());
        assert_eq!(cinema.decode(99, b"c 63 OK0cx").unwrap().value, 12);
    }
}
