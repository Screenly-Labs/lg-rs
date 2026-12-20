//! [LG Digital Signage webOS 6.0/6.1 User Guide, pp.87–123](https://cdn.assetserver.net/_assets/lg/pdf/110um5kb-use.pdf).
use super::*;
const MAX_ID: u16 = 1000;
macro_rules! source {
    () => {
        "LG Digital Signage webOS 6.0/6.1 User Guide"
    };
}
framing!(9600, false, "", "");
records! {
    97 wo SiApp "xb" "FF" { value: 0xE8 } "E8";
    120 rw QuickStart "sn 0E" "FF" { value: 0..=1 } "01";
    120 rw Vectorscope "sn E7" "FF" { value: 0..=1 } "01";
    121 rw Waveform "sn E8" "FF" { value: 0..=1 } "01";
    121 rw FalseColor "sn E9" "FF" { value: 0..=2 } "02";
    121 rw ZebraLevel "sn EA" "FF" { value: 0..=100 } "64";
    121 rw ColorLevel "sn EB" "FF" { value: 0..=100 } "64";
    121 rw SignalFormat "sn EC" "FF" { value: 0..=2 } "02";
    121 rw HdrEotf "sn ED" "FF" { value: 0..=14 } "0E";
    122 rw GenLock "sn DC" "FF" { value: 0..=1 } "01";
    122 rw SmartBrightness "sn 55" "FF" { value: 0..=3 } "03";
    122 rw MacroPreset "sn 8D" "FF" { value: 1..=16 } "10";
    123 rw Douser "sn 8E" "FF" { value: 0..=1 } "01";
    122 wo DeepColor8k "sn AF" "FF" { port: 0x70|0x90..=0x93|0x95..=0x99|0xC0..=0xC3, resolution: 0..=2 } "93 02";
    107 wo ApplyNetwork "sn 82" "FF" { target: 0x80..=0x81 } "81";
    97 rw Power "ka" "FF" { state: 0x00..=0x02 } "02";
    97 rw Aspect "kc" "FF" { value: 0x02|0x06 } "02";
    97 rw BrightnessControl "jq" "FF" { value: 0x00..=0x04 } "04";
    97 rw Input "xb" "FF" { value: 0x20|0x40|0x60|0x70|0x80|0x90..=0x92|0x95..=0x98|0xA0..=0xA2|0xA5..=0xA8|0xC0|0xD0|0xE0..=0xE2|0x99|0xA9|0xC1..=0xC3|0xD1..=0xD3|0xE3|0xC5|0xD5|0xF0|0xF2..=0xF9 } "20";
    98 rw PictureMode "dx" "FF" { value: 0x00..=0x05|0x08|0x11..=0x12 } "05";
    98 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    98 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    98 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    98 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    99 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    99 rw ColorTemperature "xu" "FF" { value: 0x70..=0xD2 } "D2";
    99 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    99 rw SoundMode "dy" "FF" { value: 0x01..=0x05|0x07 } "05";
    99 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    99 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    100 rw Date "fa" "FF" { since_2010: 0x00..=0xFE, month: 0x01..=0x0C, day: 0x01..=0x1F } "FE 0C 1F";
    100 rw ClockMode "fa" "00 FF" { selector: 0x00, manual: 0x00..=0x01 } "00 01";
    100 rw Time "fx" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, second: 0x00..=0x3B } "17 3B 3B";
    100 rw NoSignalPowerOff "fg" "FF" { value: 0x00..=0x01 } "01";
    100 rw NoIrPowerOff "mn" "FF" { value: 0x00..=0x01 } "01";
    101 wo Reset "fk" "FF" { value: 0x00|0x02 } "02";
    101 ro Temperature "dn" "FF" { celsius_code: 0x00..=0xFF } "FF";
    100 rw Language "fi" "FF" { value: 0x00..=0x15 } "15";
    102 rw RedGain "jm" "FF" { value: 0x00..=0xFE } "FE";
    102 rw GreenGain "jn" "FF" { value: 0x00..=0xFE } "FE";
    102 rw BlueGain "jo" "FF" { value: 0x00..=0xFE } "FE";
    102 rw RedOffset "sx" "FF" { value: 0x00..=0x7F } "7F";
    102 rw GreenOffset "sy" "FF" { value: 0x00..=0x7F } "7F";
    102 rw BlueOffset "sz" "FF" { value: 0x00..=0x7F } "7F";
    103 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    103 rw ScreenOff "kd" "FF" { value: 0x00..=0x01 } "01";
    103 wo TileMode "dd" "FF" { columns_rows: 0x00..=0xFF } "FF";
    103 ro TileStatus "dz" "FF" { enabled: 0x00..=0x01, columns: 0x00..=0x0F, rows: 0x00..=0x0F } "01 0F 0F";
    103 rw TileId "di" "FF" { value: 0x01..=0xE1 } "E1";
    103 rw NaturalMode "dj" "FF" { value: 0x00..=0x01 } "01";
    104 rw KeyLock "km" "FF" { value: 0x00..=0x01 } "01";
    104 rw PowerOnDelay "fh" "FF" { seconds: 0x00..=0xFA } "FA";
    104 rw Dpm "fj" "FF" { value: 0x00|0x02|0x04..=0x07 } "00";
    104 rw FailOver "mi" "FF" { value: 0x00..=0x02 } "02";
    105 rw RemoteLock "tp" "FF" { value: 0x00..=0x02 } "02";
    105 rw LocalLock "to" "FF" { value: 0x00..=0x02 } "02";
    119 rw ScreenFaultDetection "tz" "FF" { value: 0x00..=0x01 } "01";
    105 ro Signal "sv 02" "FF" { present: 0x00..=0x01 } "01";
    105 ro PowerStatus "sv 03" "FF" { value: 0x00..=0x04 } "04";
    105 ro TemperatureSensors "sv 07" "FF" { mask: 0x00..=0x07 } "07";
    105 ro ScreenFault "sv 10" "FF" { value: 0x00|0x07 } "00";
    105 ro Humidity "sv 16" "FF" { percent: 0x00..=0x64 } "64";
    105 ro Orientation "sv 18" "FF" { value: 0x00..=0x05 } "05";
    106 wo DaylightSaving "sd" "FF" { boundary: 0x01..=0x02, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "02 0C 06 06 17";
    106 wo DaylightOff "sd" "FF" { off: 0x00, month: 0xFF, week: 0xFF, weekday: 0xFF, hour: 0xFF } "00 FF FF FF FF";
    106 ro DaylightStart "sd" "01 FF FF FF FF" { boundary: 0x01, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "01 0C 06 06 17";
    106 ro DaylightEnd "sd" "02 FF FF FF FF" { boundary: 0x02, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "02 0C 06 06 17";
    106 rw PmMode "sn 0C" "FF" { value: 0x00..=0x05 } "05";
    106 rw Ism "jp" "FF" { value: 0x02|0x04|0x08|0x90..=0x91 } "02";
    107 rw PowerOnStatus "tr" "FF" { value: 0x00..=0x02 } "02";
    107 rw WakeOnLan "fw" "FF" { value: 0x00..=0x01 } "01";
    107 rw OsdRotation "th" "FF" { value: 0x00..=0x03 } "03";
    108 rw TimeSync "sn 16" "FF" { value: 0x00..=0x01 } "01";
    108 rw ContentSync "tg" "FF" { value: 0x00..=0x01 } "01";
    108 rw LanChain "sn 84" "FF" { value: 0x00..=0x01 } "01";
    108 rw Beacon "sn 88" "FF" { value: 0x00..=0x01 } "01";
    108 rw BrightnessScheduling "sm" "FF" { value: 0x00..=0x01 } "01";
    108 rw ContentRotation "sn 85" "FF" { value: 0x00..=0x03 } "03";
    118 rw ScanInversion "sn 87" "FF" { value: 0x00..=0x01 } "01";
    109 wo BrightnessSchedule "ss" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, backlight: 0x00..=0x64 } "07 1E 46";
    109 wo MultiScreen "xc" "FF" { layout: 0x10|0x22..=0x25, main: 0x80|0x90..=0x92|0x95..=0x99|0xC0..=0xC3|0xF0..=0xF3, sub1: 0x80|0x90..=0x92|0x95..=0x99|0xC0..=0xC3|0xF0..=0xF3, sub2: 0x80|0x90..=0x92|0x95..=0x99|0xC0..=0xC3|0xF0..=0xF3, sub3: 0x80|0x90..=0x92|0x95..=0x99|0xC0..=0xC3|0xF0..=0xF3 } "24 90 91 92 C0";
    110 wo PaneAspect "xd" "FF" { pane: 0x01..=0x04, original: 0x00..=0x01 } "04 01";
    110 wo PaneBlank "xe" "FF" { pane: 0x01..=0x04, state: 0x00..=0x01 } "04 01";
    110 rw AlwaysOff "sn 0D" "FF" { value: 0x00..=0x01 } "01";
    110 rw Freeze "kx" "FF" { value: 0x00..=0x01 } "01";
    110 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    110 rw WirelessWake "sn 90" "FF" { value: 0x00..=0x01 } "01";
    110 rw HdmiIt "sn 99" "FF" { value: 0x00..=0x01 } "01";
    111 wo Holiday "sn 9B" "FF" { since_2010: 0x00..=0xFE, month: 0x01..=0x0C, day: 0x01..=0x1F, duration: 0x01..=0x07, repeat: 0x01..=0x02, basis: 0x01..=0x02 } "FE 0C 1F 07 02 02";
    111 wo SingleHoliday "sn 9B" "FF" { since_2010: 0x00..=0xFE, month: 0x01..=0x0C, day: 0x01..=0x1F, duration: 0x01..=0x07, repeat: 0x00 } "FE 0C 1F 07 00";
    112 rw Upnp "sn 9C" "FF" { value: 0x00..=0x01 } "01";
    112 rw DashboardLock "sn 9D" "FF" { value: 0x00..=0x01 } "01";
    112 rw UsbLock "sn 9E" "FF" { value: 0x00..=0x01 } "01";
    112 rw WifiLock "sn 9F" "FF" { value: 0x00..=0x01 } "01";
    112 rw ScreenShareLock "sn A0" "FF" { value: 0x00..=0x02 } "01";
    113 wo StorageBackup "sn A1" "FF" { value: 0x00|0x02..=0x04 } "00";
    113 rw AnalogAudio "sn A2" "FF" { value: 0x00..=0x01 } "01";
    113 rw BootLogo "sn A3" "FF" { value: 0x00..=0x01 } "01";
    113 rw SoftAp "sn A4" "FF" { value: 0x00..=0x01 } "01";
    113 wo AutoBackup "sn A1" "FF" { mode: 0x01, interval: 0x01..=0x04 } "01 04";
    114 rw NaturalSize "sn A5" "FF" { value: 0x00..=0x64 } "64";
    114 wo Play "sn A8" "FF" { value: 0x01 } "01";
    114 rw NoSignalImage "sn A9" "FF" { value: 0x00..=0x01 } "01";
    114 rw AudioOut "sn AA" "FF" { value: 0x00..=0x02 } "02";
    114 rw DpmWake "sn 0B" "FF" { value: 0x00..=0x01 } "01";
    114 ro FanStatus "dw" "FF" { normal: 0x00..=0x01, faults: 0x00..=0x0A } "00 0A";
    115 wo ApplyAll "sn 52" "FF" { value: 0x01 } "01";
    115 wo TimerOn "fd" "FF" { repeat: 0x02..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    116 wo TimerOff "fe" "FF" { repeat: 0x02..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    116 wo Multichannel "sn 76" "FF" { value: 0x01..=0x09 } "09";
    117 rw Gamma "sn AD" "FF" { value: 0x00..=0x03 } "03";
    117 rw BlackLevel "sn AE" "FF" { value: 0x00..=0x02 } "02";
    117 rw SyncMode "sn B0" "FF" { value: 0x00..=0x01 } "01";
    117 wo DeepColor "sn AF" "FF" { port: 0x70|0x90..=0x92|0x95..=0x99|0xC0..=0xC3, enabled: 0x00..=0x01 } "70 01";
    118 wo BaseInputManager "sn B1" "FF" { port: 0x90..=0x92|0x95..=0x99|0xC0..=0xC3, pc: 0x00..=0x01 } "92 01";
    122 wo InputManager "sn B1" "FF" { port: 0x90..=0x93|0x95..=0x99|0xC0..=0xC3, pc: 0x00..=0x01 } "93 01";
    118 rw PcPower "sn 8B" "FF" { value: 0x00..=0x02 } "02";
    118 rw LocalDimming "sn C1" "FF" { value: 0x00..=0x01 } "01";
    118 rw FrameControl "sn B7" "FF" { value: 0x00..=0x01 } "01";
    118 rw AutoPictureLevel "sn BE" "FF" { value: 0x00..=0x01 } "01";
    119 rw Stereo "sn C2" "FF" { value: 0x00..=0x02 } "02";
    119 rw HdrPicture "sn C4" "FF" { value: 0x00..=0x02|0x04 } "02";
    119 rw ToneMapping "sn C5" "FF" { value: 0x00..=0x01 } "01";
    119 ro BrightnessReading "mu" "FF" { pwm: 0x00..=0x64, ca_high: 0x00..=0xFF, ca_low: 0x00..=0xFF, blu1_high: 0x00..=0xFF, blu1_low: 0x00..=0xFF, blu2_high: 0x00..=0xFF, blu2_low: 0x00..=0xFF } "64 FF FF FF FF FF FF";
    119 rw DimmingLevel "sn C6" "FF" { value: 0x00..=0x03 } "03";
    120 rw UsbToHdBaseT "sn C3" "FF" { value: 0x00..=0x01 } "01";
    120 rw Calibration "sn D6" "FF" { value: 0x00..=0x01 } "01";
    120 rw Quiet "sn C7" "FF" { value: 0x00..=0x01 } "01";
    120 wo BrightnessRange "sn AB" "FF" { maximum: 0x00..=0x01, level: 0|5|10|15|20|25|30|35|40|45|50|55|60|65|70|75|80|85|90|95|100 } "01 64";
    101 wo Key "mc" "FF" { code: 0x02..=0x03|0x06..=0x09|0x0B|0x10..=0x19|0x28|0x32|0x3F..=0x41|0x43..=0x44|0x4D|0x5B|0x5F|0x61|0x63|0x71..=0x72|0x79|0x7B..=0x7C|0x7E|0x95..=0x97|0x99|0xC4..=0xC5|0xDC|0xE0..=0xE1|0x2F } "08";
}
include!("common.rs");
fn priority_port(v: u8) -> bool {
    matches!(v,0x60|0x70|0x90..=0x92|0x95..=0x99|0xc0..=0xc3)
}
/// Change six-digit password. LG Digital Signage webOS 6.0/6.1 p.120.
pub fn change_password(old: [u8; 6], new: [u8; 6]) -> Result<Request<()>> {
    pin(old, new, MAX_ID)
}
/// Read fan speeds as big-endian pairs. LG Digital Signage webOS 6.0/6.1 p.105.
pub fn fan_speeds() -> Request<Vec<u16>> {
    Request::new(
        "sv 09",
        "FF".into(),
        |s| {
            if s.is_empty() || !s.len().is_multiple_of(4) {
                return Err(Error::InvalidReply);
            }
            (0..s.len())
                .step_by(4)
                .map(|i| {
                    let value = number(&s[i..i + 4])?;
                    if value > 8200 {
                        return Err(Error::InvalidReply);
                    }
                    Ok(value as u16)
                })
                .collect()
        },
        false,
        MAX_ID,
    )
}
/// Read lux (1–1000). LG Digital Signage webOS 6.0/6.1 p.105.
pub fn illumination() -> Request<u16> {
    Request::new(
        "sv 17",
        "FF".into(),
        |s| {
            let value = number(s)?;
            if !(1..=1000).contains(&value) {
                return Err(Error::InvalidReply);
            }
            Ok(value as u16)
        },
        false,
        MAX_ID,
    )
}
/// Other models return ASCII digits encoded as hex. LG webOS 6.0/6.1 p.117.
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
/// General LED models only. LG Digital Signage webOS 6.0/6.1 p.117.
pub fn change_id(id: u16) -> Result<Request<u16>> {
    if !(1..=1000).contains(&id) {
        return Err(Error::InvalidId);
    }
    Ok(Request::new(
        "jx",
        pack(&id.to_be_bytes(), " "),
        |s| Ok(u16::from_be_bytes(unpack(s)?)),
        true,
        MAX_ID,
    ))
}
/// LCIN008 power (sn B8), LG Digital Signage webOS 6.0/6.1 p.116.
pub fn lcin_power(on: bool) -> Request<bool> {
    Request::new(
        "sn B8",
        format!("000{}", u8::from(on)),
        |s| Ok(s == "0001"),
        true,
        MAX_ID,
    )
}
/// LCIN008 brightness (sn B8). None queries the level. LG webOS 6.0/6.1 p.116.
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
/// Transfer printable data to RS-232 out. LG Digital Signage webOS 6.0/6.1 p.116.
/// The guide leaves downstream payload interpretation to the connected device.
pub fn transfer(data: &str) -> Result<Request<String>> {
    let data = text(data).map_err(|_| Error::InvalidField("transfer"))?;
    Ok(Request::new("sn CB", data, text, false, MAX_ID))
}
macro_rules! timers {
    ($ty:ident,$read:ident,$delete:ident) => {
        #[doc=concat!("Read ",stringify!($ty),". LG Digital Signage webOS 6.0/6.1 pp.115–116.")]
        pub fn $read(slot: Slot) -> Result<Request<$ty>> {
            Ok(Request::new(
                $ty::CODE,
                format!("{:02X} FF FF", selector(slot, false)?),
                $ty::parse,
                false,
                MAX_ID,
            ))
        }
        #[doc=concat!("Delete ",stringify!($ty),". LG Digital Signage webOS 6.0/6.1 pp.115–116.")]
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

fn selector(slot: Slot, delete: bool) -> Result<u8> {
    let n = slot.index(21)?;
    Ok(match (delete, n <= 15) {
        (false, true) => 0xf0 + n,
        (true, true) => 0xe0 + n,
        (false, false) => 0xa0 + n - 15,
        (true, false) => 0xb0 + n - 15,
    })
}

/// Phase shift, sn EE, LG webOS 6.0/6.1 p.121. The two bytes form a single field.
pub fn phase_shift(degrees: u16) -> Result<Request<u16>> {
    if degrees > 360 {
        return Err(Error::InvalidLevel);
    }
    Ok(Request::new(
        "sn EE",
        format!("{degrees:04X}"),
        |s| Ok(u16::from_be_bytes(unpack(s)?)),
        true,
        MAX_ID,
    ))
}

/// Cinema LED sn 8F, LG webOS 6.0/6.1 p.123. Use the wire index because the 2K offsets conflict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    TwoK(u8),
    FourK(u16),
}
impl Position {
    /// Set video position per LG webOS 6.0/6.1 p.123.
    pub fn write(self) -> Result<Request<Self>> {
        let n = match self {
            Self::TwoK(v @ 0..=222) => u16::from(v),
            Self::FourK(v @ 0..=444) => v,
            _ => return Err(Error::InvalidLevel),
        };
        Ok(Request::new(
            "sn 8F",
            pack(&n.to_be_bytes(), " "),
            if matches!(self, Self::TwoK(_)) {
                |s| Ok(Self::TwoK(unpack::<2>(s)?[1]))
            } else {
                |s| Ok(Self::FourK(u16::from_be_bytes(unpack(s)?)))
            },
            true,
            MAX_ID,
        ))
    }
}

/// SI Server Setting sn CA selectors 01–09, LG webOS 6.0/6.1 User Guide p.123.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Server {
    Address(Ipv4Addr),
    Port(u16),
    Secure(bool),
    UseFqdn(bool),
    Fqdn(Vec<u8>),
    /// 0 none, 1 local, 2 remote, 3 USB.
    Launch(u8),
    Ipk(bool),
    AutoSet(bool),
    RemoteUpgrade(bool),
}
impl Server {
    /// Encode the variable-length value and validate the echoed fields (p.123).
    pub fn write(&self) -> Result<Request<Self>> {
        let data = match self {
            Self::Address(a) => [&[1][..], &a.octets()].concat(),
            Self::Port(p) => [&[2][..], &p.to_be_bytes()].concat(),
            Self::Secure(b) => vec![3, *b as u8],
            Self::UseFqdn(b) => vec![4, *b as u8],
            Self::Fqdn(v)
                if (1..=64).contains(&v.len()) && v.iter().all(|b| (0x21..=0xfe).contains(b)) =>
            {
                [&[5, v.len() as u8][..], v].concat()
            }
            Self::Launch(n @ 0..=3) => vec![6, *n],
            Self::Ipk(b) => vec![7, *b as u8],
            Self::AutoSet(b) => vec![8, *b as u8],
            Self::RemoteUpgrade(b) => vec![9, *b as u8],
            _ => return Err(Error::InvalidField("SI server")),
        };
        Ok(Request::new(
            "sn CA",
            pack(&data, " "),
            |s| {
                Ok(match list(s)?.as_slice() {
                    [1, a, b, c, d] => Self::Address(Ipv4Addr::new(*a, *b, *c, *d)),
                    [2, a, b] => Self::Port(u16::from_be_bytes([*a, *b])),
                    [3, b] => Self::Secure(*b == 1),
                    [4, b] => Self::UseFqdn(*b == 1),
                    [5, _, v @ ..] => Self::Fqdn(v.to_vec()),
                    [6, n] => Self::Launch(*n),
                    [7, b] => Self::Ipk(*b == 1),
                    [8, b] => Self::AutoSet(*b == 1),
                    [9, b] => Self::RemoteUpgrade(*b == 1),
                    _ => return Err(Error::InvalidReply),
                })
            },
            true,
            MAX_ID,
        ))
    }
}

#[cfg(test)]
mod extra {
    use super::*;
    #[test]
    fn server_fields() {
        // LG webOS 6.0/6.1 p.123, examples and selector table.
        use Server::*;
        for (v, d) in [
            (Address([192, 168, 0, 1].into()), "01 C0 A8 00 01"),
            (Port(22), "02 00 16"),
            (Secure(true), "03 01"),
            (UseFqdn(false), "04 00"),
            (
                Fqdn(b"http://www.abc.com".to_vec()),
                "05 12 68 74 74 70 3A 2F 2F 77 77 77 2E 61 62 63 2E 63 6F 6D",
            ),
            (Launch(3), "06 03"),
            (Ipk(true), "07 01"),
            (AutoSet(false), "08 00"),
            (RemoteUpgrade(true), "09 01"),
        ] {
            let r = v.write().unwrap();
            assert_eq!(r.encode(1).unwrap(), format!("sn 01 CA {d}\r").as_bytes());
            assert_eq!(
                r.decode(1, format!("n 01 OKCA{}x", d.replace(' ', "")).as_bytes())
                    .unwrap(),
                v
            );
        }
        assert!(Fqdn(vec![]).write().is_err());
    }
    #[test]
    fn limits() {
        // LG webOS 6.0/6.1 pp.97,115–116,121,123.
        assert!(Input { value: 0xf1 }.write().is_err());
        let p = phase_shift(360).unwrap();
        assert_eq!(p.encode(1).unwrap(), b"sn 01 EE 0168\r");
        assert_eq!(p.decode(1, b"n 01 OKEE0168x").unwrap(), 360);
        assert!(phase_shift(361).is_err());
        for (v, d) in [
            (Position::TwoK(222), "00 DE"),
            (Position::FourK(444), "01 BC"),
        ] {
            let r = v.write().unwrap();
            assert_eq!(r.encode(1).unwrap(), format!("sn 01 8F {d}\r").as_bytes());
            assert_eq!(
                r.decode(1, format!("n 01 OK8F{}x", d.replace(' ', "")).as_bytes())
                    .unwrap(),
                v
            );
        }
        assert_eq!(
            timer_on_at(Slot(16)).unwrap().encode(1).unwrap(),
            b"fd 01 A1 FF FF\r"
        );
        assert_eq!(
            delete_timer_off(Delete::One(Slot(21)))
                .unwrap()
                .encode(1)
                .unwrap(),
            b"fe 01 B6 FF FF\r"
        );
        assert!(timer_off_at(Slot(22)).is_err());
    }
}
