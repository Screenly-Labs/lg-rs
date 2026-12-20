//! [LG UN560H Commercial Mode Setup Guide 206-4402](https://media.us.lg.com/m/31ef13976f7c206e/original/206-4402_UN560H_Comm_Mode_Setup_Rev_B.pdf).
use super::*;
const MAX_ID: u16 = 1000;
macro_rules! source {
    () => {
        "LG UN560H Commercial Mode Setup Guide 206-4402"
    };
}
framing!(9600, false, "", "");
records! {
    93 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    93 rw Aspect "kc" "FF" {value:1|2|4|5|6|9} "05";
    93 rw ScreenMute "kd" "FF" { value: 0x00..=0x01|0x10 } "01";
    94 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    94 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    94 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    94 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    94 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    94 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    94 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    94 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    94 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    95 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    95 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    95 wo Equalizer "jv" "FF" { value: 0x00..=0x14|0x20..=0x34|0x40..=0x54|0x60..=0x74|0x80..=0x94 } "14";
    96 rw ChannelAdd "mb" "FF" { value: 0x00..=0x01 } "01";
    96 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    95 wo Tune "ma" "FF" {physical:0..=135,major_high:0..=39,major_low:0..=255,minor_high:0..=3,minor_low:0..=255,source:0..=6|0x22..=0x26|0x43..=0x46|0x63..=0x66} "00 00 1E 00 03 22" where |v:&Tune| {
    let physical=match v.source {
    0|2=>(2..=69).contains(&v.physical),
    1=>(1..=125).contains(&v.physical),
    3..=6|0x43..=0x46=>(1..=135).contains(&v.physical),
    _=>v.physical==0};
    physical && (v.source<2 || ((1..=9999).contains(&u16::from_be_bytes([v.major_high,v.major_low])) && u16::from_be_bytes([v.minor_high,v.minor_low])<=999))
    };
    96 rw Input "xb" "FF" {value:0..=2|0x10|0x11|0x20|0x21|0x40|0x41|0x60|0x90..=0x93} "02";
    98 wo Key "mc" "FF" {code:0x10..=0x19|0x00|0x01|0x02|0x03|0x06|0x07|0x08|0x09|0x0A|0x0B|0x0C|0x0E|0x1A|0x28|0x39|0x40|0x41|0x43|0x44|0x4C|0x5A|0x5B|0x60|0x61|0x63|0x71|0x72|0x79|0x7C|0x7E|0x8E|0x8F|0x91|0xAA|0xAB|0xB0|0xB1|0xBA|0xBF|0xC0|0xC1|0xC2|0xC3|0xC4|0xC5|0xCC|0xCE|0xD0|0xD4|0xD5|0xD6|0xDA|0xDC|0xE8|0xE9} "0C";
    96 wo BlockAtsc "md" "FF" { physical: 0x00..=0xFF, major_high: 0x00..=0x27, major_low: 0x00..=0xFF, minor_high: 0x00..=0x27, minor_low: 0x00..=0xFF, source: 0x02|0x06|0x0B, block: 0x00..=0x01 } "12 00 12 00 02 06 01" where |v:&BlockAtsc| u16::from_be_bytes([v.major_high,v.major_low])<=9999 && u16::from_be_bytes([v.minor_high,v.minor_low])<=999 && match v.source {2=>(2..=69).contains(&v.physical),_=>(1..=135).contains(&v.physical)};
}

/// Installer item 030, UN560H Commercial Mode Setup Guide 206-4402 p.43.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ports {
    pub mpi: bool,
    pub serial: bool,
    pub lan: bool,
    pub ack_mask: bool,
}
impl Ports {
    /// Decode the menu value in CPU-CTV (true) or FTG/P:C (false) mode.
    pub fn from_menu(value: u8, cpu_ctv: bool) -> Result<Self> {
        let (mpi, serial, lan) = match value {
            0 | 1 => (cpu_ctv, cpu_ctv, cpu_ctv),
            2 | 3 => (true, false, false),
            4 | 5 => (false, true, false),
            6 | 7 => (false, false, true),
            _ => return Err(Error::InvalidField("EXTCTL/ACKMASK")),
        };
        Ok(Self {
            mpi,
            serial,
            lan,
            ack_mask: value % 2 == 1,
        })
    }
    /// Attach a caller-established LAN stream. Connection details require LG documentation (p.91).
    pub fn over_lan<T: crate::Transport>(self, stream: T, id: u16) -> Result<crate::Monitor<T>> {
        if !self.lan {
            return Err(Error::Unsupported);
        }
        crate::Monitor::addressed(stream, id)
    }
}
#[test]
fn port_table() {
    // UN560H 206-4402 p.43 installer setting and p.93 aspect table.
    for n in 0..=7 {
        for ctv in [false, true] {
            let p = Ports::from_menu(n, ctv).unwrap();
            assert_eq!(p.mpi, (ctv && n < 2) || matches!(n, 2 | 3));
            assert_eq!(p.serial, (ctv && n < 2) || matches!(n, 4 | 5));
            assert_eq!(p.lan, (ctv && n < 2) || matches!(n, 6 | 7));
            assert_eq!(p.ack_mask, n % 2 == 1);
            assert_eq!(
                p.over_lan(std::io::Cursor::new(Vec::<u8>::new()), 1000)
                    .is_ok(),
                p.lan
            );
        }
    }
    assert!(Ports::from_menu(8, true).is_err());
    assert!(Aspect { value: 5 }.write().is_ok());
    assert!(ur770::Aspect { value: 5 }.write().is_err());
}
