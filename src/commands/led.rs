//! [LG Digital Signage webOS 4.0 LED User Guide](https://gscs-b2c.lge.com/open/downloadFile?fileId=PcuG2cVR9vN8jNAAwyBmrg).
use super::*;
const MAX_ID: u16 = 1000;
macro_rules! source {
    () => {
        "LG Digital Signage webOS 4.0 LED User Guide"
    };
}
framing!(9600, false, "", "");
records! {
    76 wo ApplyNetwork "sn 82" "FF" { target: 0x80..=0x81 } "81";
    66 rw Power "ka" "FF" { state: 0x00..=0x02 } "02";
    66 rw Aspect "kc" "FF" { value: 0x02|0x06 } "02";
    66 rw BrightnessControl "jq" "FF" { value: 0x00..=0x04 } "04";
    66 rw Input "xb" "FF" { value: 0x20|0x40|0x60|0x70|0x80|0x90..=0x92|0x95..=0x98|0xA0..=0xA2|0xA5..=0xA8|0xC0|0xD0|0xE0..=0xE2|0x99|0xA9|0xC1..=0xC3|0xD1..=0xD3|0xE3|0xF0..=0xF9 } "20";
    67 rw PictureMode "dx" "FF" { value: 0x00..=0x05|0x08|0x11..=0x12 } "05";
    67 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    67 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    67 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    67 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    67 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    67 rw ColorTemperature "xu" "FF" { value: 0x70..=0xD2 } "D2";
    68 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    68 rw SoundMode "dy" "FF" { value: 0x01..=0x05|0x07 } "05";
    68 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    68 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    68 rw Date "fa" "FF" { since_2010: 0x00..=0xFE, month: 0x01..=0x0C, day: 0x01..=0x1F } "FE 0C 1F";
    68 rw ClockMode "fa" "00 FF" { selector: 0x00, manual: 0x00..=0x01 } "00 01";
    68 rw Time "fx" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, second: 0x00..=0x3B } "17 3B 3B";
    69 rw NoSignalPowerOff "fg" "FF" { value: 0x00..=0x01 } "01";
    69 rw NoIrPowerOff "mn" "FF" { value: 0x00..=0x01 } "01";
    69 wo Reset "fk" "FF" { value: 0x00|0x02 } "02";
    69 ro Temperature "dn" "FF" { celsius_code: 0x00..=0xFF } "FF";
    69 rw Language "fi" "FF" { value: 0x00..=0x14 } "14";
    70 rw RedGain "jm" "FF" { value: 0x00..=0xFE } "FE";
    70 rw GreenGain "jn" "FF" { value: 0x00..=0xFE } "FE";
    70 rw BlueGain "jo" "FF" { value: 0x00..=0xFE } "FE";
    71 rw RedOffset "sx" "FF" { value: 0x00..=0x7F } "7F";
    71 rw GreenOffset "sy" "FF" { value: 0x00..=0x7F } "7F";
    71 rw BlueOffset "sz" "FF" { value: 0x00..=0x7F } "7F";
    71 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    71 rw ScreenOff "kd" "FF" { value: 0x00..=0x01 } "01";
    71 wo TileMode "dd" "FF" { columns_rows: 0x00..=0xFF } "FF";
    72 ro TileStatus "dz" "FF" { enabled: 0x00..=0x01, columns: 0x00..=0x0F, rows: 0x00..=0x0F } "01 0F 0F";
    72 rw TileId "di" "FF" { value: 0x01..=0xE1 } "E1";
    72 rw NaturalMode "dj" "FF" { value: 0x00..=0x01 } "01";
    72 rw KeyLock "km" "FF" { value: 0x00..=0x01 } "01";
    72 rw PowerOnDelay "fh" "FF" { seconds: 0x00..=0xFA } "FA";
    72 rw Dpm "fj" "FF" { value: 0x00|0x02|0x04..=0x07 } "00";
    73 rw FailOver "mi" "FF" { value: 0x00..=0x02 } "02";
    73 rw RemoteLock "tp" "FF" { value: 0x00..=0x02 } "02";
    73 rw LocalLock "to" "FF" { value: 0x00..=0x02 } "02";
    88 rw ScreenFaultDetection "tz" "FF" { value: 0x00..=0x01 } "01";
    74 ro Signal "sv 02" "FF" { present: 0x00..=0x01 } "01";
    74 ro PowerStatus "sv 03" "FF" { value: 0x00..=0x04 } "04";
    74 ro TemperatureSensors "sv 07" "FF" { mask: 0x00..=0x07 } "07";
    74 ro ScreenFault "sv 10" "FF" { value: 0x00|0x07 } "00";
    74 ro Humidity "sv 16" "FF" { percent: 0x00..=0x64 } "64";
    74 ro Orientation "sv 18" "FF" { value: 0x00..=0x05 } "05";
    75 wo DaylightSaving "sd" "FF" { boundary: 0x01..=0x02, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "02 0C 06 06 17";
    75 wo DaylightOff "sd" "FF" { off: 0x00, month: 0xFF, week: 0xFF, weekday: 0xFF, hour: 0xFF } "00 FF FF FF FF";
    75 ro DaylightStart "sd" "01 FF FF FF FF" { boundary: 0x01, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "01 0C 06 06 17";
    75 ro DaylightEnd "sd" "02 FF FF FF FF" { boundary: 0x02, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "02 0C 06 06 17";
    75 rw PmMode "sn 0C" "FF" { value: 0x00..=0x05 } "05";
    75 rw Ism "jp" "FF" { value: 0x02|0x04|0x08|0x90..=0x91 } "02";
    76 rw PowerOnStatus "tr" "FF" { value: 0x00..=0x02 } "02";
    76 rw WakeOnLan "fw" "FF" { value: 0x00..=0x01 } "01";
    76 rw OsdRotation "th" "FF" { value: 0x00..=0x03 } "03";
    77 rw TimeSync "sn 16" "FF" { value: 0x00..=0x01 } "01";
    77 rw ContentSync "tg" "FF" { value: 0x00..=0x01 } "01";
    77 rw LanChain "sn 84" "FF" { value: 0x00..=0x01 } "01";
    77 rw Beacon "sn 88" "FF" { value: 0x00..=0x01 } "01";
    77 rw BrightnessScheduling "sm" "FF" { value: 0x00..=0x01 } "01";
    77 rw ContentRotation "sn 85" "FF" { value: 0x00..=0x03 } "03";
    87 rw ScanInversion "sn 87" "FF" { value: 0x00..=0x01 } "01";
    78 wo BrightnessSchedule "ss" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, backlight: 0x00..=0x64 } "07 1E 46";
    78 wo MultiScreen "xc" "FF" { layout: 0x10|0x22..=0x25, main: 0x80|0x90..=0x92|0x95..=0x99|0xC0..=0xC3, sub1: 0x80|0x90..=0x92|0x95..=0x99|0xC0..=0xC3, sub2: 0x80|0x90..=0x92|0x95..=0x99|0xC0..=0xC3, sub3: 0x80|0x90..=0x92|0x95..=0x99|0xC0..=0xC3 } "24 90 91 92 C0";
    79 wo PaneAspect "xd" "FF" { pane: 0x01..=0x04, original: 0x00..=0x01 } "04 01";
    79 wo PaneBlank "xe" "FF" { pane: 0x01..=0x04, state: 0x00..=0x01 } "04 01";
    79 rw AlwaysOff "sn 0D" "FF" { value: 0x00..=0x01 } "01";
    79 rw Freeze "kx" "FF" { value: 0x00..=0x01 } "01";
    79 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    79 rw WirelessWake "sn 90" "FF" { value: 0x00..=0x01 } "01";
    80 rw HdmiIt "sn 99" "FF" { value: 0x00..=0x01 } "01";
    80 wo Holiday "sn 9B" "FF" { since_2010: 0x00..=0xFE, month: 0x01..=0x0C, day: 0x01..=0x1F, duration: 0x01..=0x07, repeat: 0x01..=0x02, basis: 0x01..=0x02 } "FE 0C 1F 07 02 02";
    80 wo SingleHoliday "sn 9B" "FF" { since_2010: 0x00..=0xFE, month: 0x01..=0x0C, day: 0x01..=0x1F, duration: 0x01..=0x07, repeat: 0x00 } "FE 0C 1F 07 00";
    81 rw Upnp "sn 9C" "FF" { value: 0x00..=0x01 } "01";
    81 rw DashboardLock "sn 9D" "FF" { value: 0x00..=0x01 } "01";
    81 rw UsbLock "sn 9E" "FF" { value: 0x00..=0x01 } "01";
    81 rw WifiLock "sn 9F" "FF" { value: 0x00..=0x01 } "01";
    81 rw ScreenShareLock "sn A0" "FF" { value: 0x00..=0x01 } "01";
    82 wo StorageBackup "sn A1" "FF" { value: 0x00|0x02..=0x04 } "00";
    82 rw AnalogAudio "sn A2" "FF" { value: 0x00..=0x01 } "01";
    82 rw BootLogo "sn A3" "FF" { value: 0x00..=0x01 } "01";
    82 rw SoftAp "sn A4" "FF" { value: 0x00..=0x01 } "01";
    82 wo AutoBackup "sn A1" "FF" { mode: 0x01, interval: 0x01..=0x04 } "01 04";
    83 rw NaturalSize "sn A5" "FF" { value: 0x00..=0x64 } "64";
    83 wo Play "sn A8" "FF" { value: 0x01 } "01";
    83 rw NoSignalImage "sn A9" "FF" { value: 0x00..=0x01 } "01";
    83 rw AudioOut "sn AA" "FF" { value: 0x00..=0x02 } "02";
    83 rw DpmWake "sn 0B" "FF" { value: 0x00..=0x01 } "01";
    83 ro FanStatus "dw" "FF" { normal: 0x00..=0x01, faults: 0x00..=0x0A } "00 0A";
    84 wo ApplyAll "sn 52" "FF" { value: 0x01 } "01";
    84 wo TimerOn "fd" "FF" { repeat: 0x02..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    85 wo TimerOff "fe" "FF" { repeat: 0x02..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    85 wo Multichannel "sn 76" "FF" { value: 0x01..=0x09 } "09";
    86 rw Gamma "sn AD" "FF" { value: 0x00..=0x03 } "03";
    86 rw BlackLevel "sn AE" "FF" { value: 0x00..=0x02 } "02";
    86 rw SyncMode "sn B0" "FF" { value: 0x00..=0x01 } "01";
    86 wo DeepColor "sn AF" "FF" { port: 0x70|0x90..=0x92|0x95..=0x99|0xC0..=0xC3, enabled: 0x00..=0x01 } "70 01";
    87 wo InputManager "sn B1" "FF" { port: 0x90..=0x92|0x95..=0x99|0xC0..=0xC3, pc: 0x00..=0x01 } "92 01";
    87 rw PcPower "sn 8B" "FF" { value: 0x00..=0x02 } "02";
    87 rw LocalDimming "sn C1" "FF" { value: 0x00..=0x01 } "01";
    87 rw FrameControl "sn B7" "FF" { value: 0x00..=0x01 } "01";
    87 rw AutoPictureLevel "sn BE" "FF" { value: 0x00..=0x01 } "01";
    88 rw Stereo "sn C2" "FF" { value: 0x00..=0x02 } "02";
    88 rw HdrPicture "sn C4" "FF" { value: 0x00..=0x02|0x04 } "02";
    88 rw ToneMapping "sn C5" "FF" { value: 0x00..=0x01 } "01";
    88 ro BrightnessReading "mu" "FF" { pwm: 0x00..=0x64, ca_high: 0x00..=0xFF, ca_low: 0x00..=0xFF, blu1_high: 0x00..=0xFF, blu1_low: 0x00..=0xFF, blu2_high: 0x00..=0xFF, blu2_low: 0x00..=0xFF } "64 FF FF FF FF FF FF";
    89 rw DimmingLevel "sn C6" "FF" { value: 0x00..=0x03 } "03";
    89 rw UsbToHdBaseT "sn C3" "FF" { value: 0x00..=0x01 } "01";
    89 rw Calibration "sn D6" "FF" { value: 0x00..=0x01 } "01";
    89 rw Quiet "sn C7" "FF" { value: 0x00..=0x01 } "01";
    89 wo BrightnessRange "sn AB" "FF" { maximum: 0x00..=0x01, level: 0|5|10|15|20|25|30|35|40|45|50|55|60|65|70|75|80|85|90|95|100 } "01 64";
    69 wo Key "mc" "FF" { code: 0x02..=0x03|0x06..=0x09|0x0B|0x10..=0x19|0x28|0x32|0x3F..=0x41|0x43..=0x44|0x4D|0x5B|0x5F|0x61|0x63|0x71..=0x72|0x79|0x7B..=0x7C|0x7E|0x95..=0x97|0x99|0xC4..=0xC5|0xDC|0xE0..=0xE1|0x2F } "08";
}
include!("common.rs");
fn priority_port(v: u8) -> bool {
    matches!(v,0x60|0x70|0x90..=0x92|0x95..=0x99|0xc0..=0xc3)
}
/// Change six-digit password. LG Digital Signage webOS 4.0 LED p.89.
pub fn change_password(old: [u8; 6], new: [u8; 6]) -> Result<Request<()>> {
    pin(old, new, MAX_ID)
}
/// Read fan speeds as big-endian pairs. LG Digital Signage webOS 4.0 LED p.74.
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
/// Read lux (1–1000). LG Digital Signage webOS 4.0 LED p.74.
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
/// Other models return ASCII digits encoded as hex. LG webOS 4.0 LED p.86.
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
/// General LED models only. LG Digital Signage webOS 4.0 LED p.86.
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
/// LCIN008 power (sn B8), LG Digital Signage webOS 4.0 LED p.85.
pub fn lcin_power(on: bool) -> Request<bool> {
    Request::new(
        "sn B8",
        format!("000{}", u8::from(on)),
        |s| Ok(s == "0001"),
        true,
        MAX_ID,
    )
}
/// LCIN008 brightness (sn B8). None queries the level. LG webOS 4.0 LED p.85.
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
/// Transfer printable data to RS-232 out. LG Digital Signage webOS 4.0 LED p.85.
/// The guide leaves downstream payload interpretation to the connected device.
pub fn transfer(data: &str) -> Result<Request<String>> {
    let data = text(data).map_err(|_| Error::InvalidField("transfer"))?;
    Ok(Request::new("sn CB", data, text, false, MAX_ID))
}
macro_rules! timers {
    ($ty:ident,$read:ident,$delete:ident) => {
        #[doc=concat!("Read ",stringify!($ty),". LG Digital Signage webOS 4.0 LED pp.84–85.")]
        pub fn $read(slot: Slot) -> Result<Request<$ty>> {
            Ok(Request::new(
                $ty::CODE,
                format!("F{} FF FF", slot.index(7)?),
                $ty::parse,
                false,
                MAX_ID,
            ))
        }
        #[doc=concat!("Delete ",stringify!($ty),". LG Digital Signage webOS 4.0 LED pp.84–85.")]
        pub fn $delete(target: Delete) -> Result<Request<()>> {
            Ok(Request::new(
                $ty::CODE,
                format!("{:02X} FF FF", target.code(7)?),
                |_| Ok(()),
                true,
                MAX_ID,
            ))
        }
    };
}
timers!(TimerOn, timer_on_at, delete_timer_on);
timers!(TimerOff, timer_off_at, delete_timer_off);
