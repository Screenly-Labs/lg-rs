//! [LG Monitor Signage 32–65SM5B/SM5KB and 43–55SM3B owner’s manual (PDF pages)](https://www.laptopsdirect.co.uk/PDFs/55SM5KB_UserManual1.PDF?v=1).
//! Commands 01–68, PDF pp.59–74 (printed webOS section pp.26–41).
use super::variable::*;
use super::*;
use std::net::Ipv4Addr;
const MAX_ID: u16 = 1000;
macro_rules! source {
    () => {
        "LG Monitor Signage SM5B/SM5KB/SM3B owner’s manual (PDF pages)"
    };
}
framing!(9600, false, "", "");
records! {
    62 rw Power "ka" "FF" { state: 0x00..=0x01 } "01";
    62 rw Input "xb" "FF" { value: 0x40|0x60|0x70|0x80|0x90..=0x91|0xA0..=0xA1|0xC0|0xD0 } "D0";
    62 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04|0x06|0x09|0x10..=0x1F } "1F";
    62 rw EnergySaving "jq" "FF" { value: 0x00..=0x05 } "05";
    62 rw PictureMode "dx" "FF" { value: 0x00..=0x06|0x08..=0x09|0x11 } "11";
    62 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    63 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    63 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    63 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    63 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    63 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    63 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    64 rw SoundMode "dy" "FF" { value: 0x01..=0x05|0x07 } "07";
    64 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    64 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    64 rw Date "fa" "FF" { since_2010: 0x04..=0x1B, month: 0x01..=0x0C, day: 0x01..=0x1F } "1B 0C 1F";
    64 rw ClockMode "fa" "00 FF" { selector: 0x00, manual: 0x00..=0x01 } "00 01";
    64 rw Time "fx" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, second: 0x00..=0x3B } "17 3B 3B";
    64 rw OffSchedule "fc" "FF" { value: 0x00..=0x01 } "01";
    64 rw OnSchedule "fb" "FF" { value: 0x00..=0x01 } "01";
    65 wo TimerOff "fe" "FF" { repeat: 0x01..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    65 wo TimerOn "fd" "FF" { repeat: 0x01..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    66 wo TimerInput "fu" "FF" { value: 0x40|0x60|0x70|0xA0..=0xA1|0xD0 } "D0";
    66 rw NoSignalPowerOff "fg" "FF" { value: 0x00..=0x01 } "01";
    66 rw AutoPowerOff "mn" "FF" { value: 0x00..=0x01 } "01";
    66 rw Language "fi" "FF" { value: 0x00..=0x12 } "12";
    67 wo Reset "fk" "FF" { value: 0x00|0x02 } "02";
    67 ro Temperature "dn" "FF" { value: 0x00..=0xFF } "FF";
    67 wo Key "mc" "FF" { code: 0x02..=0x03|0x06..=0x09|0x0B|0x10..=0x19|0x28|0x2F|0x32|0x3F..=0x41|0x43..=0x44|0x4D|0x5B|0x5F|0x61|0x63|0x71..=0x72|0x79|0x7B..=0x7C|0x7E|0x8E..=0x8F|0x95|0x99|0xB0..=0xB1|0xBA|0xC4..=0xC5|0xDC|0xE0..=0xE1 } "08";
    68 rw RedGain "jm" "FF" { value: 0x00..=0xFE } "FE";
    68 rw GreenGain "jn" "FF" { value: 0x00..=0xFE } "FE";
    68 rw BlueGain "jo" "FF" { value: 0x00..=0xFE } "FE";
    68 rw RedOffset "sx" "FF" { value: 0x00..=0x7F } "7F";
    68 rw GreenOffset "sy" "FF" { value: 0x00..=0x7F } "7F";
    68 rw BlueOffset "sz" "FF" { value: 0x00..=0x7F } "7F";
    69 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    69 rw ScreenOff "kd" "FF" { value: 0x00..=0x01 } "01";
    69 wo TileMode "dd" "FF" { columns_rows: 0x00..=0xFF } "FF";
    69 ro TileStatus "dz" "FF" { enabled: 0x00..=0x01, columns: 0x00..=0x0F, rows: 0x00..=0x0F } "01 0F 0F";
    69 rw TileId "di" "FF" { value: 0x01..=0xE1 } "E1";
    69 rw NaturalMode "dj" "FF" { value: 0x00..=0x01 } "01";
    70 rw Dpm "fj" "FF" { value: 0x00..=0x07 } "07";
    70 rw KeyLock "km" "FF" { value: 0x00..=0x01 } "01";
    70 rw PowerOnDelay "fh" "FF" { seconds: 0x00..=0xFA } "FA";
    70 rw FailOver "mi" "FF" { value: 0x00..=0x02 } "02";
    71 rw ScreenFaultDetection "tz" "FF" { value: 0x00..=0x01 } "01";
    71 rw Speaker "dv" "FF" { value: 0x00..=0x01 } "01";
    71 wo DaylightSaving "sd" "FF" { boundary: 0x01..=0x02, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "02 0C 06 06 17";
    71 wo DaylightOff "sd" "FF" { off: 0x00, month: 0xFF, week: 0xFF, weekday: 0xFF, hour: 0xFF } "00 FF FF FF FF";
    71 ro DaylightStart "sd" "01 FF FF FF FF" { boundary: 0x01, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "01 0C 06 06 17";
    71 ro DaylightEnd "sd" "02 FF FF FF FF" { boundary: 0x02, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "02 0C 06 06 17";
    71 rw RemoteLock "tp" "FF" { value: 0x00..=0x02 } "02";
    71 rw LocalLock "to" "FF" { value: 0x00..=0x02 } "02";
    71 ro Signal "sv 02" "FF" { present: 0x00..=0x01 } "01";
    71 ro PowerStatus "sv 03" "FF" { value: 0x00..=0x02 } "02";
    71 ro ScreenFault "sv 10" "FF" { value: 0x00|0x07 } "07";
    72 rw PmMode "sn 0C" "FF" { value: 0x00..=0x03 } "03";
    72 rw Ism "jp" "FF" { value: 0x04|0x08|0x20|0x90 } "90";
    72 wo ApplyNetwork "sn 82" "FF" { target: 0x80..=0x81 } "81";
    72 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    72 rw HorizontalPosition "fq" "FF" { value: 0x00..=0x64 } "64";
    73 rw VerticalPosition "fr" "FF" { value: 0x00..=0x64 } "64";
    73 rw HorizontalSize "fs" "FF" { value: 0x00..=0x64 } "64";
    73 rw PowerOnStatus "tr" "FF" { value: 0x00..=0x02 } "02";
    73 rw WakeOnLan "fw" "FF" { value: 0x00..=0x01 } "01";
    73 rw IntelligentAuto "ti" "FF" { value: 0x00..=0x01 } "01";
    73 rw OsdRotation "th" "FF" { value: 0x00..=0x01 } "01";
    74 rw InitialSettingsReset "tn" "FF" { value: 0x00..=0x01 } "01";
    74 rw TimeSync "sn 16" "FF" { value: 0x00..=0x01 } "01";
    74 rw ContentSync "tg" "FF" { value: 0x00..=0x01 } "01";
}
include!("diagnostics.rs");
const SLOTS: u8 = 7;
include!("indexed.rs");
include!("network.rs");
include!("tile.rs");
include!("failover.rs");
fn priority_port(v: u8) -> bool {
    matches!(v, 0x40 | 0x60 | 0x70 | 0x90..=0x91 | 0xc0)
}
impl Power {
    /// Power command 01, PDF p.62.
    pub const OFF: Self = Self { state: 0 };
    /// Power command 01, PDF p.62.
    pub const ON: Self = Self { state: 1 };
}
