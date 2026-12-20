//! [LG Digital Signage webOS 2.0 User Guide](https://inquirecontent2.ingrammicro.com/User-Manual/1059826937.pdf).
//! Commands 01–86, pp.34–53. Printed and PDF page numbers coincide.
use super::variable::*;
use super::*;
use std::net::Ipv4Addr;
const MAX_ID: u16 = 1000;
macro_rules! source {
    () => {
        "LG Digital Signage webOS 2.0 User Guide"
    };
}
framing!(9600, false, "", "");
records! {
    38 rw Power "ka" "FF" { state: 0x00..=0x01 } "01";
    38 rw Input "xb" "FF" { value: 0x20|0x40|0x60|0x70|0x80|0x90..=0x92|0x95..=0x96|0xA0..=0xA2|0xA5..=0xA6|0xC0|0xD0|0xE0..=0xE2 } "20";
    38 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04|0x06|0x09|0x10..=0x1F|0x21|0x30..=0x31 } "31";
    38 rw EnergySaving "jq" "FF" { value: 0x00..=0x05 } "05";
    38 rw PictureMode "dx" "FF" { value: 0x00..=0x06|0x08..=0x09|0x10..=0x11 } "11";
    39 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    39 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    39 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    39 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    39 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    39 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    39 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    40 rw SoundMode "dy" "FF" { value: 0x01..=0x05|0x07 } "07";
    40 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    40 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    40 rw Date "fa" "FF" { since_2010: 0x04..=0x1B, month: 0x01..=0x0C, day: 0x01..=0x1F } "1B 0C 1F";
    40 rw ClockMode "fa" "00 FF" { selector: 0x00, manual: 0x00..=0x01 } "00 01";
    40 rw Time "fx" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, second: 0x00..=0x3B } "17 3B 3B";
    40 rw OffSchedule "fc" "FF" { value: 0x00..=0x01 } "01";
    40 rw OnSchedule "fb" "FF" { value: 0x00..=0x01 } "01";
    41 wo TimerOff "fe" "FF" { repeat: 0x01..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    41 wo TimerOn "fd" "FF" { repeat: 0x01..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    42 wo TimerInput "fu" "FF" { value: 0x40|0x60|0x70|0xA0..=0xA2|0xA5..=0xA6|0xD0 } "A0";
    42 rw NoSignalPowerOff "fg" "FF" { value: 0x00..=0x01 } "01";
    42 rw AutoPowerOff "mn" "FF" { value: 0x00..=0x01 } "01";
    42 rw Language "fi" "FF" { value: 0x00..=0x12 } "12";
    43 wo Reset "fk" "FF" { value: 0x00..=0x02 } "02";
    43 ro Temperature "dn" "FF" { value: 0x00..=0xFF } "FF";
    43 wo Key "mc" "FF" { code: 0x02..=0x03|0x06..=0x09|0x0B|0x10..=0x19|0x28|0x2F|0x32|0x3F..=0x41|0x43..=0x44|0x4D|0x5B|0x5F|0x61|0x63|0x71..=0x72|0x79|0x7B..=0x7C|0x7E|0x8E..=0x8F|0x95|0x99|0xB0..=0xB1|0xBA|0xC4..=0xC5|0xDC|0xE0..=0xE1 } "08";
    44 rw RedGain "jm" "FF" { value: 0x00..=0xFE } "FE";
    44 rw GreenGain "jn" "FF" { value: 0x00..=0xFE } "FE";
    44 rw BlueGain "jo" "FF" { value: 0x00..=0xFE } "FE";
    44 rw RedOffset "sx" "FF" { value: 0x00..=0x7F } "7F";
    44 rw GreenOffset "sy" "FF" { value: 0x00..=0x7F } "7F";
    44 rw BlueOffset "sz" "FF" { value: 0x00..=0x7F } "7F";
    45 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    45 rw ScreenOff "kd" "FF" { value: 0x00..=0x01 } "01";
    45 wo TileMode "dd" "FF" { columns_rows: 0x00..=0xFF } "FF";
    45 ro TileStatus "dz" "FF" { enabled: 0x00..=0x01, columns: 0x00..=0x0F, rows: 0x00..=0x0F } "01 0F 0F";
    45 rw TileId "di" "FF" { value: 0x01..=0xE1 } "E1";
    45 rw NaturalMode "dj" "FF" { value: 0x00..=0x01 } "01";
    46 rw Dpm "fj" "FF" { value: 0x00..=0x07 } "07";
    46 rw KeyLock "km" "FF" { value: 0x00..=0x01 } "01";
    46 rw PowerOnDelay "fh" "FF" { seconds: 0x00..=0xFA } "FA";
    46 rw FailOver "mi" "FF" { value: 0x00..=0x02 } "02";
    47 rw RemoteLock "tp" "FF" { value: 0x00..=0x02 } "02";
    47 rw LocalLock "to" "FF" { value: 0x00..=0x02 } "02";
    47 ro Signal "sv 02" "FF" { present: 0x00..=0x01 } "01";
    47 ro PowerStatus "sv 03" "FF" { value: 0x00..=0x02 } "02";
    47 ro ScreenFault "sv 10" "FF" { value: 0x00|0x07 } "07";
    47 rw ScreenFaultDetection "tz" "FF" { value: 0x00..=0x01 } "01";
    47 rw Speaker "dv" "FF" { value: 0x00..=0x01 } "01";
    47 wo DaylightSaving "sd" "FF" { boundary: 0x01..=0x02, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "02 0C 06 06 17";
    47 wo DaylightOff "sd" "FF" { off: 0x00, month: 0xFF, week: 0xFF, weekday: 0xFF, hour: 0xFF } "00 FF FF FF FF";
    47 ro DaylightStart "sd" "01 FF FF FF FF" { boundary: 0x01, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "01 0C 06 06 17";
    47 ro DaylightEnd "sd" "02 FF FF FF FF" { boundary: 0x02, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "02 0C 06 06 17";
    48 rw PmMode "sn 0C" "FF" { value: 0x00..=0x03 } "03";
    48 rw Ism "jp" "FF" { value: 0x01|0x02|0x04|0x08|0x20|0x80|0x90..=0x91 } "91";
    48 wo ApplyNetwork "sn 82" "FF" { target: 0x80..=0x81 } "81";
    48 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    48 rw HorizontalPosition "fq" "FF" { value: 0x00..=0x64 } "64";
    49 rw VerticalPosition "fr" "FF" { value: 0x00..=0x64 } "64";
    49 rw HorizontalSize "fs" "FF" { value: 0x00..=0x64 } "64";
    49 rw PowerOnStatus "tr" "FF" { value: 0x00..=0x02 } "02";
    49 rw WakeOnLan "fw" "FF" { value: 0x00..=0x01 } "01";
    49 rw IntelligentAuto "ti" "FF" { value: 0x00..=0x01 } "01";
    49 rw OsdRotation "th" "FF" { value: 0x00..=0x02 } "02";
    50 rw InitialSettingsReset "tn" "FF" { value: 0x00..=0x01 } "01";
    50 rw TimeSync "sn 16" "FF" { value: 0x00..=0x01 } "01";
    50 rw ContentSync "tg" "FF" { value: 0x00..=0x01 } "01";
    50 rw Pivot "ta" "FF" { value: 0x00..=0x01 } "01";
    50 rw StudioMode "sn 83" "FF" { value: 0x00..=0x01 } "01";
    50 rw LanChain "sn 84" "FF" { value: 0x00..=0x01 } "01";
    50 rw ContentRotation "sn 85" "FF" { value: 0x00..=0x03 } "03";
    51 rw DpmWake "sn 0B" "FF" { value: 0x00..=0x01 } "01";
    51 rw ScanInversion "sn 87" "FF" { value: 0x00..=0x01 } "01";
    51 rw Beacon "sn 88" "FF" { value: 0x00..=0x01 } "01";
    51 rw RotationAspect "sn 89" "FF" { original: 0x00..=0x01 } "01";
    51 rw BrightnessScheduling "sm" "FF" { value: 0x00..=0x01 } "01";
    52 wo BrightnessSchedule "ss" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, backlight: 0x00..=0x64 } "07 1E 46";
    52 wo MultiScreen "xc" "FF" { layout: 0x10|0x22..=0x24, main: 0x20|0x40|0x60|0x80|0x90..=0x92|0x95..=0x96|0xC0, sub1: 0x20|0x40|0x60|0x80|0x90..=0x92|0x95..=0x96|0xC0, sub2: 0x20|0x40|0x60|0x80|0x90..=0x92|0x95..=0x96|0xC0, sub3: 0x20|0x40|0x60|0x80|0x90..=0x92|0x95..=0x96|0xC0 } "24 90 91 96 C0";
    52 wo PaneAspect "xd" "FF" { pane: 0x01..=0x04, original: 0x00..=0x01 } "04 01";
    53 wo PaneBlank "xe" "FF" { pane: 0x01..=0x04, state: 0x00..=0x01 } "04 01";
    53 rw AlwaysOff "sn 0D" "FF" { value: 0x00..=0x01 } "01";
    53 rw Freeze "kx" "FF" { value: 0x00..=0x01 } "01";
    53 rw WirelessWake "sn 90" "FF" { value: 0x00..=0x01 } "01";
    53 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    53 rw Upnp "sn 9C" "FF" { value: 0x00..=0x01 } "01";
}
include!("diagnostics.rs");
const SLOTS: u8 = 7;
include!("indexed.rs");
include!("network.rs");
include!("brightness.rs");
include!("tile.rs");
include!("failover.rs");
fn priority_port(v: u8) -> bool {
    matches!(v, 0x40 | 0x60 | 0x70 | 0x90..=0x92 | 0x95..=0x96 | 0xc0)
}
impl Power {
    /// Power command 01, p.38.
    pub const OFF: Self = Self { state: 0 };
    /// Power command 01, p.38.
    pub const ON: Self = Self { state: 1 };
}
impl Freeze {
    /// Screen Video Freeze, p.53: data 00 turns the freeze function on.
    pub const ON: Self = Self { value: 0 };
    /// Screen Video Freeze, p.53: data 01 turns the freeze function off.
    pub const OFF: Self = Self { value: 1 };
}
