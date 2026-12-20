//! [LG ProBeam BU50RG/BU60RG/DBU510RG/BU53RG DLP projector owner’s manual (2023, PDF pages)](https://www.projectorcentral.com/pdf/projector_manual_12347.pdf).
//! Controlling Multiple Products, commands 01–95, PDF pp.114–137, IR codes
//! PDF pp.112–113. The PDF bundles a 57-page safety booklet ahead of the
//! owner’s manual, so the printed page is the PDF page minus 57.
//! The [ProBeam BU70QGA owner’s manual](https://www.manualsdir.com/manuals/859085/lg-probeam-bu70qga-7000-lumen-4k-laser-smprojector.html?page=114)
//! repeats the same commands on manualsdir viewer pp.110–135 (two lower).
use super::variable::*;
use super::*;
use std::net::Ipv4Addr;
/// Set IDs 1–1000 (01H–3E8H), PDF p.120.
const MAX_ID: u16 = 1000;
macro_rules! source {
    () => {
        "LG ProBeam BU50RG/BU60RG/BU53RG owner’s manual (PDF pages)"
    };
}
framing!(9600, false, "", "");
records! {
    121 rw Power "ka" "FF" { state: 0x00..=0x02 } "02";
    121 rw Input "xb" "FF" { value: 0x90..=0x92|0xA0..=0xA2|0xC0|0xD0|0xE0..=0xE3 } "A2";
    121 wo SiApp "xb" "FF" { value: 0xE8 } "E8";
    121 rw Aspect "kc" "FF" { value: 0x02|0x06 } "06";
    121 rw BrightnessControl "jq" "FF" { value: 0x01..=0x03 } "03";
    121 rw PictureMode "dx" "FF" { value: 0x00..=0x05|0x11..=0x12 } "12";
    121 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    121 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    122 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    122 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    122 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    122 rw ColorTemperature "xu" "FF" { value: 0x70..=0xD3 } "D3";
    122 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    122 rw SoundMode "dy" "FF" { value: 0x01..=0x05|0x07 } "07";
    122 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    122 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    123 rw Date "fa" "FF" { since_2010: 0x00..=0xFE, month: 0x01..=0x0C, day: 0x01..=0x1F } "FE 0C 1F";
    123 rw ClockMode "fa" "00 FF" { selector: 0x00, manual: 0x00..=0x01 } "00 01";
    123 rw Time "fx" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, second: 0x00..=0x3B } "17 3B 3B";
    123 rw NoSignalPowerOff "fg" "FF" { value: 0x00..=0x01 } "01";
    123 rw NoIrPowerOff "mn" "FF" { value: 0x00..=0x01 } "01";
    123 rw Language "fi" "FF" { value: 0x00..=0x04|0x06..=0x15 } "15";
    124 wo Reset "fk" "FF" { value: 0x00|0x02 } "02";
    124 ro Temperature "dn" "FF" { celsius_code: 0x00..=0xFF } "FF";
    124 wo Key "mc" "FF" { code: 0x02..=0x03|0x06..=0x09|0x0B|0x10..=0x19|0x28|0x2F|0x32|0x40..=0x41|0x43..=0x44|0x4D|0x57|0x5B|0x5F|0x61|0x63|0x71..=0x72|0x79|0x7C|0x7E|0x84|0x95|0x98|0xAA|0xC4..=0xC5|0xE0..=0xE1 } "08";
    124 rw RedGain "jm" "FF" { value: 0x00..=0xFE } "FE";
    124 rw GreenGain "jn" "FF" { value: 0x00..=0xFE } "FE";
    124 rw BlueGain "jo" "FF" { value: 0x00..=0xFE } "FE";
    125 rw RedOffset "sx" "FF" { value: 0x00..=0x7F } "7F";
    125 rw GreenOffset "sy" "FF" { value: 0x00..=0x7F } "7F";
    125 rw BlueOffset "sz" "FF" { value: 0x00..=0x7F } "7F";
    125 rw ScreenOff "kd" "FF" { value: 0x00..=0x01 } "01";
    125 wo TileMode "dd" "FF" { columns_rows: 0x00..=0xFF } "FF";
    125 ro TileStatus "dz" "FF" { enabled: 0x00..=0x01, columns: 0x00..=0x0F, rows: 0x00..=0x0F } "01 0F 0F";
    125 rw TileId "di" "FF" { value: 0x01..=0xE1 } "E1";
    126 rw Dpm "fj" "FF" { value: 0x00|0x02|0x04..=0x07 } "07";
    126 rw KeyLock "km" "FF" { value: 0x00..=0x01 } "01";
    126 rw PowerOnDelay "fh" "FF" { seconds: 0x00..=0xFA } "FA";
    126 rw FailOver "mi" "FF" { value: 0x00..=0x02 } "02";
    126 rw RemoteLock "tp" "FF" { value: 0x00..=0x02 } "02";
    127 rw LocalLock "to" "FF" { value: 0x00..=0x02 } "02";
    127 ro Signal "sv 02" "FF" { present: 0x00..=0x01 } "01";
    127 ro PowerStatus "sv 03" "FF" { value: 0x00..=0x03 } "03";
    127 wo DaylightSaving "sd" "FF" { boundary: 0x01..=0x02, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "02 0C 06 06 17";
    127 wo DaylightOff "sd" "FF" { off: 0x00, month: 0xFF, week: 0xFF, weekday: 0xFF, hour: 0xFF } "00 FF FF FF FF";
    127 ro DaylightStart "sd" "01 FF FF FF FF" { boundary: 0x01, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "01 0C 06 06 17";
    127 ro DaylightEnd "sd" "02 FF FF FF FF" { boundary: 0x02, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "02 0C 06 06 17";
    127 rw PmMode "sn 0C" "FF" { value: 0x00..=0x03|0x05 } "05";
    128 wo ApplyNetwork "sn 82" "FF" { target: 0x80..=0x81 } "81";
    128 rw PowerOnStatus "tr" "FF" { value: 0x00..=0x02 } "02";
    128 rw WakeOnLan "fw" "FF" { value: 0x00..=0x01 } "01";
    128 rw OsdRotation "th" "FF" { value: 0x00..=0x03 } "03";
    129 rw TimeSync "sn 16" "FF" { value: 0x00..=0x01 } "01";
    129 rw ContentSync "tg" "FF" { value: 0x00..=0x01 } "01";
    129 rw ContentRotation "sn 85" "FF" { value: 0x00..=0x03 } "03";
    129 rw Beacon "sn 88" "FF" { value: 0x00..=0x01 } "01";
    129 wo MultiScreen "xc" "FF" { layout: 0x10|0x22..=0x25, main: 0x90..=0x92|0xC0, sub1: 0x90..=0x92|0xC0, sub2: 0x90..=0x92|0xC0, sub3: 0x90..=0x92|0xC0 } "24 90 91 92 C0";
    130 wo PaneAspect "xd" "FF" { pane: 0x01..=0x04, original: 0x00..=0x01 } "04 01";
    130 wo PaneBlank "xe" "FF" { pane: 0x01..=0x04, state: 0x00..=0x01 } "04 01";
    130 rw AlwaysOff "sn 0D" "FF" { value: 0x00..=0x01 } "01";
    130 rw Freeze "kx" "FF" { value: 0x00..=0x01 } "01";
    130 rw WirelessWake "sn 90" "FF" { value: 0x00..=0x01 } "01";
    130 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    130 rw HdmiIt "sn 99" "FF" { value: 0x00..=0x01 } "01";
    131 wo Holiday "sn 9B" "FF" { since_2010: 0x00..=0xFE, month: 0x01..=0x0C, day: 0x01..=0x1F, duration: 0x01..=0x07, repeat: 0x01..=0x02, basis: 0x01..=0x02 } "FE 0C 1F 07 02 02";
    131 wo SingleHoliday "sn 9B" "FF" { since_2010: 0x00..=0xFE, month: 0x01..=0x0C, day: 0x01..=0x1F, duration: 0x01..=0x07, repeat: 0x00 } "FE 0C 1F 07 00";
    132 rw Upnp "sn 9C" "FF" { value: 0x00..=0x01 } "01";
    132 rw DashboardLock "sn 9D" "FF" { value: 0x00..=0x01 } "01";
    132 rw UsbLock "sn 9E" "FF" { value: 0x00..=0x01 } "01";
    132 rw WifiLock "sn 9F" "FF" { value: 0x00..=0x01 } "01";
    132 rw ScreenShareLock "sn A0" "FF" { value: 0x00..=0x02 } "02";
    132 wo StorageBackup "sn A1" "FF" { value: 0x00|0x02..=0x04 } "04";
    133 rw BootLogo "sn A3" "FF" { value: 0x00..=0x01 } "01";
    133 rw SoftAp "sn A4" "FF" { value: 0x00..=0x01 } "01";
    133 wo Play "sn A8" "FF" { value: 0x01 } "01";
    133 rw NoSignalImage "sn A9" "FF" { value: 0x00..=0x01 } "01";
    133 rw AudioOut "sn AA" "FF" { value: 0x00..=0x02 } "02";
    133 rw DpmWake "sn 0B" "FF" { value: 0x00..=0x01 } "01";
    133 wo ApplyAll "sn 52" "FF" { value: 0x01 } "01";
    134 wo TimerOn "fd" "FF" { repeat: 0x02..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    134 wo TimerOff "fe" "FF" { repeat: 0x02..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    135 wo Multichannel "sn 76" "FF" { value: 0x01..=0x09 } "09";
    135 rw Gamma "sn AD" "FF" { value: 0x00..=0x03 } "03";
    135 rw BlackLevel "sn AE" "FF" { value: 0x00..=0x02 } "02";
    136 wo DeepColor "sn AF" "FF" { port: 0x90..=0x91|0xC0, enabled: 0x00..=0x01 } "C0 01";
    136 rw SyncMode "sn B0" "FF" { value: 0x00..=0x01 } "01";
    136 wo InputManager "sn B1" "FF" { port: 0x90..=0x92|0xC0, pc: 0x00..=0x01 } "92 01";
    136 rw PcPower "sn 8B" "FF" { value: 0x00..=0x02 } "02";
    136 rw AutoPictureLevel "sn BE" "FF" { value: 0x00..=0x01 } "01";
    136 rw Stereo "sn C2" "FF" { value: 0x00..=0x02 } "02";
    137 rw HdrPicture "sn C4" "FF" { value: 0x00..=0x02|0x04 } "04";
    137 rw ToneMapping "sn C5" "FF" { value: 0x00..=0x01 } "01";
    137 rw Calibration "sn D6" "FF" { value: 0x00..=0x01 } "01";
    137 rw QuickStart "sn 0E" "FF" { value: 0x00..=0x01 } "01";
}
include!("network.rs");
include!("tile.rs");

fn priority_port(v: u8) -> bool {
    matches!(v, 0x90..=0x92 | 0xc0)
}
/// Product serial number in ASCII (fy), command 25, PDF p.124.
pub fn serial_number() -> Request<String> {
    Request::new("fy", "FF".into(), text, false, MAX_ID)
}
/// Time elapsed since power on, in hexadecimal (dl), command 24, PDF p.124.
/// No unit is given.
pub fn elapsed() -> Request<u64> {
    Request::new("dl", "FF".into(), number, false, MAX_ID)
}
/// Software version (fz), command 26, PDF p.124.
pub fn software_version() -> Request<String> {
    Request::new("fz", "FF".into(), text, false, MAX_ID)
}
/// Fail-over input priority (mj), command 41, PDF p.126. Select
/// `FailOver::CUSTOM` first. The number of inputs depends on the model.
pub fn priorities(ports: &[u8]) -> Result<Request<Vec<u8>>> {
    if ports.is_empty() || !ports.iter().copied().all(priority_port) {
        return Err(Error::InvalidField("priority input"));
    }
    Ok(Request::new("mj", pack(ports, " "), list, true, MAX_ID))
}
/// Read the Set ID (jx FF), command 82, PDF p.135. The reply is the
/// decimal Set ID as ASCII codes in hex, for example `31303030` for 1000.
pub fn set_id() -> Request<u16> {
    Request::new(
        "jx",
        "FF".into(),
        |s| {
            let digits = list(s)?;
            if !digits.iter().all(u8::is_ascii_digit) {
                return Err(Error::InvalidReply);
            }
            String::from_utf8(digits)
                .ok()
                .and_then(|v| v.parse().ok())
                .filter(|v| (1..=1000).contains(v))
                .ok_or(Error::InvalidReply)
        },
        false,
        MAX_ID,
    )
}
/// Change the six-digit password (sn A7), command 93, PDF p.137.
pub fn change_password(old: [u8; 6], new: [u8; 6]) -> Result<Request<()>> {
    pin(old, new, MAX_ID)
}
/// Play Backup Content set to Auto Capture Images (sn A1 01), command 69,
/// PDF p.132. Interval 01 30 minutes, 02 1 hour, 03 2 hours, 04 3 hours.
/// The diagram joins Data1 and Data2 without a space.
pub fn auto_capture(interval: u8) -> Result<Request<u8>> {
    if !(1..=4).contains(&interval) {
        return Err(Error::InvalidField("interval"));
    }
    Ok(Request::new(
        "sn A1",
        format!("01{interval:02X}"),
        |s| {
            let [1, v @ 1..=4] = unpack(s)? else {
                return Err(Error::InvalidReply);
            };
            Ok(v)
        },
        true,
        MAX_ID,
    ))
}
/// LCIN008 power (sn B8 00), command 79, PDF p.135.
pub fn lcin_power(on: bool) -> Request<bool> {
    Request::new(
        "sn B8",
        format!("000{}", u8::from(on)),
        |s| match s {
            "0000" => Ok(false),
            "0001" => Ok(true),
            _ => Err(Error::InvalidReply),
        },
        true,
        MAX_ID,
    )
}
/// LCIN008 brightness 0–100 (sn B8 01). None reads the level. Command 79,
/// PDF p.135.
pub fn lcin_brightness(level: Option<u8>) -> Result<Request<u8>> {
    if level.is_some_and(|v| v > 100) {
        return Err(Error::InvalidLevel);
    }
    Ok(Request::new(
        "sn B8",
        format!("01{:02X}", level.unwrap_or(255)),
        |s| {
            let [1, v @ 0..=100] = unpack(s)? else {
                return Err(Error::InvalidReply);
            };
            Ok(v)
        },
        level.is_some(),
        MAX_ID,
    ))
}
/// Transfer printable data to RS-232C out (sn CB), command 80, PDF p.135.
/// The reply is the connected device’s response, kept as text.
pub fn transfer(data: &str) -> Result<Request<String>> {
    let data = text(data).map_err(|_| Error::InvalidField("transfer"))?;
    Ok(Request::new("sn CB", data, text, false, MAX_ID))
}

macro_rules! timers {
    ($ty:ident,$read:ident,$delete:ident) => {
        #[doc=concat!("Read one ",stringify!($ty)," slot (1–21), PDF p.134.")]
        pub fn $read(slot: Slot) -> Result<Request<$ty>> {
            Ok(Request::new(
                $ty::CODE,
                format!("{:02X} FF FF", selector(slot, false)?),
                $ty::parse,
                false,
                MAX_ID,
            ))
        }
        #[doc=concat!("Delete one or all ",stringify!($ty)," slots, PDF p.134.")]
        pub fn $delete(target: Delete) -> Result<Request<()>> {
            Ok(Request::new(
                $ty::CODE,
                format!(
                    "{:02X} FF FF",
                    match target {
                        Delete::All => 0xe0,
                        Delete::One(slot) => selector(slot, true)?,
                    }
                ),
                |_| Ok(()),
                true,
                MAX_ID,
            ))
        }
    };
}
timers!(TimerOn, timer_on_at, delete_timer_on);
timers!(TimerOff, timer_off_at, delete_timer_off);

/// F1–FF/A1–A6 read and E1–EF/B1–B6 delete slots 1–15 and 16–21 (PDF p.134).
fn selector(slot: Slot, delete: bool) -> Result<u8> {
    let n = slot.index(21)?;
    Ok(match (delete, n <= 15) {
        (false, true) => 0xf0 + n,
        (true, true) => 0xe0 + n,
        (false, false) => 0xa0 + n - 15,
        (true, false) => 0xb0 + n - 15,
    })
}

/// Remove one or all of the seven holiday schedules (sn 9B), PDF p.131.
pub fn delete_holiday(target: Delete) -> Result<Request<()>> {
    Ok(Request::new(
        "sn 9B",
        format!("{:02X}", target.code(7)?),
        |_| Ok(()),
        true,
        MAX_ID,
    ))
}
/// One holiday schedule (sn 9B), PDF p.131.
#[derive(Debug, PartialEq, Eq)]
pub enum HolidayEntry {
    Once(SingleHoliday),
    Recurring(Holiday),
}
/// Read holiday schedule 1–7 (sn 9B F1–F7 FF), PDF p.131.
pub fn holiday_at(slot: Slot) -> Result<Request<HolidayEntry>> {
    Ok(Request::new(
        "sn 9B",
        format!("F{} FF", slot.index(7)?),
        |s| {
            let data = s.get(2..).ok_or(Error::InvalidReply)?;
            if data.len() == 10 {
                SingleHoliday::parse(data).map(HolidayEntry::Once)
            } else {
                Holiday::parse(data).map(HolidayEntry::Recurring)
            }
        },
        false,
        MAX_ID,
    ))
}

impl Power {
    /// Command 01, PDF p.121.
    pub const OFF: Self = Self { state: 0 };
    /// Command 01, PDF p.121.
    pub const ON: Self = Self { state: 1 };
    /// Command 01, restart, PDF p.121.
    pub const RESTART: Self = Self { state: 2 };
}
impl FailOver {
    /// Command 40, PDF p.126.
    pub const OFF: Self = Self { value: 0 };
    /// Command 40, PDF p.126.
    pub const AUTO: Self = Self { value: 1 };
    /// Command 40, User Setting, used with `priorities`. PDF p.126.
    pub const CUSTOM: Self = Self { value: 2 };
}
impl Freeze {
    /// Stop Video, PDF p.130: data 00 turns the Stop Video feature on.
    pub const ON: Self = Self { value: 0 };
    /// Stop Video, PDF p.130: data 01 turns the Stop Video feature off.
    pub const OFF: Self = Self { value: 1 };
}
impl Osd {
    /// OSD Lock, PDF p.130: data 00 locks the OSD.
    pub const LOCK: Self = Self { value: 0 };
    /// OSD Lock, PDF p.130: data 01 unlocks the OSD.
    pub const UNLOCK: Self = Self { value: 1 };
}
impl AudioEnabled {
    /// Mute on, PDF p.122: data 00 mutes (volume off).
    pub const MUTE: Self = Self { value: 0 };
    /// Mute on, PDF p.122: data 01 is mute off (volume on).
    pub const UNMUTE: Self = Self { value: 1 };
}

#[cfg(test)]
mod extra {
    use super::*;
    #[test]
    fn variable_payloads() {
        // Set ID example, PDF p.135: “x 01 OK31x” and “x 3e8 OK31303030x”.
        let r = set_id();
        assert_eq!(r.encode(1).unwrap(), b"jx 01 FF\r");
        assert_eq!(r.decode(1, b"x 01 OK31x").unwrap(), 1);
        assert_eq!(set_id().encode(1000).unwrap(), b"jx 3E8 FF\r");
        assert_eq!(set_id().decode(1000, b"x 3e8 OK31303030x").unwrap(), 1000);
        let r = auto_capture(4).unwrap();
        assert_eq!(r.encode(1).unwrap(), b"sn 01 A1 0104\r");
        assert_eq!(r.decode(1, b"n 01 OKA10104x").unwrap(), 4);
        assert!(auto_capture(0).is_err());
        let r = lcin_brightness(Some(100)).unwrap();
        assert_eq!(r.encode(1).unwrap(), b"sn 01 B8 0164\r");
        assert_eq!(r.decode(1, b"n 01 OKB80164x").unwrap(), 100);
        assert_eq!(
            lcin_brightness(None).unwrap().encode(1).unwrap(),
            b"sn 01 B8 01FF\r"
        );
        assert!(lcin_brightness(Some(101)).is_err());
        let r = lcin_power(true);
        assert_eq!(r.encode(1).unwrap(), b"sn 01 B8 0001\r");
        assert!(r.decode(1, b"n 01 OKB80001x").unwrap());
        let r = change_password([0, 0, 0, 0, 0, 0], [1, 2, 3, 4, 5, 6]).unwrap();
        assert_eq!(r.encode(1).unwrap(), b"sn 01 A7 000000 123456\r");
        r.decode(1, b"n 01 OKA7 000000 123456x").unwrap();
        let r = priorities(&[0x90, 0x91, 0x92, 0xC0]).unwrap();
        assert_eq!(r.encode(1).unwrap(), b"mj 01 90 91 92 C0\r");
        assert!(priorities(&[0xA0]).is_err());
        // Network examples, PDF p.128.
        let r = stage_ip(IpMode::Manual {
            address: [10, 177, 223, 241].into(),
            mask: [255, 255, 254, 0].into(),
            gateway: [10, 177, 222, 1].into(),
        });
        assert_eq!(
            r.encode(1).unwrap(),
            b"sn 01 80 01 010177223241 255255254000 010177222001\r"
        );
        assert_eq!(
            stage_dns([156, 147, 35, 18].into()).encode(1).unwrap(),
            b"sn 01 81 156147035018\r"
        );
        // Timer examples, PDF p.134.
        assert_eq!(
            timer_on_at(Slot(1)).unwrap().encode(1).unwrap(),
            b"fd 01 F1 FF FF\r"
        );
        assert_eq!(
            delete_timer_off(Delete::One(Slot(1)))
                .unwrap()
                .encode(1)
                .unwrap(),
            b"fe 01 E1 FF FF\r"
        );
        assert_eq!(
            timer_off_at(Slot(21)).unwrap().encode(1).unwrap(),
            b"fe 01 A6 FF FF\r"
        );
        assert!(timer_on_at(Slot(22)).is_err());
        assert_eq!(
            holiday_at(Slot(7)).unwrap().encode(1).unwrap(),
            b"sn 01 9B F7 FF\r"
        );
        assert!(Input { value: 0xE8 }.write().is_err());
        assert!(Language { value: 0x05 }.write().is_err());
    }
}
