//! [LG Digital Signage webOS 3.2 User Guide](https://cdn.cs.1worldsync.com/2a/aa/2aaad4fc-bb6d-4ce3-8c0b-1a5a3db9e6d9.pdf).
use super::*;
const MAX_ID: u16 = 255;
macro_rules! source {
    () => {
        "LG Digital Signage webOS 3.2 User Guide"
    };
}
framing!(9600, false, "", "");
records! {
    69 wo ApplyNetwork "sn 82" "FF" { target: 0x80..=0x81 } "81";
    59 rw Power "ka" "FF" { state: 0x00..=0x02 } "02";
    59 rw Aspect "kc" "FF" { value: 0x02|0x06 } "02";
    59 rw BrightnessControl "jq" "FF" { value: 0x00..=0x05 } "05";
    59 rw Input "xb" "FF" { value: 0x20|0x40|0x60|0x70|0x80|0x90..=0x92|0x95..=0x98|0xA0..=0xA2|0xA5..=0xA8|0xC0|0xD0|0xE0..=0xE2 } "20";
    59 rw PictureMode "dx" "FF" { value: 0x00..=0x06|0x08..=0x09|0x11 } "06";
    60 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    60 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    60 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    60 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    60 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    60 rw ColorTemperature "xu" "FF" { value: 0x70..=0xD2 } "D2";
    61 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    61 rw SoundMode "dy" "FF" { value: 0x01..=0x05|0x07 } "05";
    61 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    61 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    61 rw Date "fa" "FF" { since_2010: 0x00..=0xFE, month: 0x01..=0x0C, day: 0x01..=0x1F } "FE 0C 1F";
    61 rw ClockMode "fa" "00 FF" { selector: 0x00, manual: 0x00..=0x01 } "00 01";
    61 rw Time "fx" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, second: 0x00..=0x3B } "17 3B 3B";
    62 rw NoSignalPowerOff "fg" "FF" { value: 0x00..=0x01 } "01";
    62 rw NoIrPowerOff "mn" "FF" { value: 0x00..=0x01 } "01";
    62 wo Reset "fk" "FF" { value: 0x00..=0x02 } "02";
    62 ro Temperature "dn" "FF" { celsius_code: 0x00..=0xFF } "FF";
    62 rw Language "fi" "FF" { value: 0x00..=0x13 } "13";
    63 rw RedGain "jm" "FF" { value: 0x00..=0xFE } "FE";
    63 rw GreenGain "jn" "FF" { value: 0x00..=0xFE } "FE";
    63 rw BlueGain "jo" "FF" { value: 0x00..=0xFE } "FE";
    64 rw RedOffset "sx" "FF" { value: 0x00..=0x7F } "7F";
    64 rw GreenOffset "sy" "FF" { value: 0x00..=0x7F } "7F";
    64 rw BlueOffset "sz" "FF" { value: 0x00..=0x7F } "7F";
    64 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    64 rw ScreenOff "kd" "FF" { value: 0x00..=0x01 } "01";
    64 wo TileMode "dd" "FF" { columns_rows: 0x00..=0xFF } "FF";
    65 ro TileStatus "dz" "FF" { enabled: 0x00..=0x01, columns: 0x00..=0x0F, rows: 0x00..=0x0F } "01 0F 0F";
    65 rw TileId "di" "FF" { value: 0x01..=0xE1 } "E1";
    65 rw NaturalMode "dj" "FF" { value: 0x00..=0x01 } "01";
    65 rw KeyLock "km" "FF" { value: 0x00..=0x01 } "01";
    65 rw PowerOnDelay "fh" "FF" { seconds: 0x00..=0xFA } "FA";
    65 rw Dpm "fj" "FF" { value: 0x00|0x04..=0x07 } "00";
    66 rw FailOver "mi" "FF" { value: 0x00..=0x02 } "02";
    66 rw RemoteLock "tp" "FF" { value: 0x00..=0x02 } "02";
    66 rw LocalLock "to" "FF" { value: 0x00..=0x02 } "02";
    67 rw ScreenFaultDetection "tz" "FF" { value: 0x00..=0x01 } "01";
    67 ro Signal "sv 02" "FF" { present: 0x00..=0x01 } "01";
    67 ro PowerStatus "sv 03" "FF" { value: 0x00..=0x04 } "04";
    67 ro TemperatureSensors "sv 07" "FF" { mask: 0x00..=0x07 } "07";
    67 ro ScreenFault "sv 10" "FF" { value: 0x00|0x07 } "00";
    67 ro LuminanceFault "sv 05" "FF" { value: 0x00..=0x03 } "03";
    67 ro ActiveSensor "sv 06" "FF" { value: 0x00..=0x01 } "01";
    67 ro LastTemperatures "sv 08" "FF" { top: 0x00..=0xFF, bottom: 0x00..=0xFF, main: 0x00..=0xFF } "FF FF FF";
    67 ro FanSpeed "sv 09" "FF" { high: 0x00..=0xFF, low: 0x00..=0xFF } "FF FF";
    68 wo DaylightSaving "sd" "FF" { boundary: 0x01..=0x02, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "02 0C 06 06 17";
    68 wo DaylightOff "sd" "FF" { off: 0x00, month: 0xFF, week: 0xFF, weekday: 0xFF, hour: 0xFF } "00 FF FF FF FF";
    68 ro DaylightStart "sd" "01 FF FF FF FF" { boundary: 0x01, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "01 0C 06 06 17";
    68 ro DaylightEnd "sd" "02 FF FF FF FF" { boundary: 0x02, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "02 0C 06 06 17";
    68 rw PmMode "sn 0C" "FF" { value: 0x00..=0x04 } "04";
    68 rw Ism "jp" "FF" { value: 0x01|0x02|0x04|0x08|0x20|0x80|0x90..=0x91 } "01";
    69 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    69 rw HorizontalPosition "fq" "FF" { value: 0x00..=0x64 } "64";
    69 rw VerticalPosition "fr" "FF" { value: 0x00..=0x64 } "64";
    70 rw HorizontalSize "fs" "FF" { value: 0x00..=0x64 } "64";
    70 rw IntelligentAuto "ti" "FF" { value: 0x00..=0x01 } "01";
    70 rw PowerOnStatus "tr" "FF" { value: 0x00..=0x02 } "02";
    70 rw WakeOnLan "fw" "FF" { value: 0x00..=0x01 } "01";
    70 rw OsdRotation "th" "FF" { value: 0x00..=0x03 } "03";
    70 rw TimeSync "sn 16" "FF" { value: 0x00..=0x01 } "01";
    71 rw ContentSync "tg" "FF" { value: 0x00..=0x01 } "01";
    71 rw LanChain "sn 84" "FF" { value: 0x00..=0x01 } "01";
    71 rw Beacon "sn 88" "FF" { value: 0x00..=0x01 } "01";
    71 rw BrightnessScheduling "sm" "FF" { value: 0x00..=0x01 } "01";
    71 rw ContentRotation "sn 85" "FF" { value: 0x00..=0x03 } "03";
    71 rw ScanInversion "sn 87" "FF" { value: 0x00..=0x01 } "01";
    72 wo BrightnessSchedule "ss" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, backlight: 0x00..=0x64 } "07 1E 46";
    72 wo MultiScreen "xc" "FF" { layout: 0x10|0x22..=0x24, main: 0x80|0x90..=0x92|0x95..=0x98|0xC0, sub1: 0x80|0x90..=0x92|0x95..=0x98|0xC0, sub2: 0x80|0x90..=0x92|0x95..=0x98|0xC0, sub3: 0x80|0x90..=0x92|0x95..=0x98|0xC0 } "24 90 91 92 C0";
    72 wo PaneAspect "xd" "FF" { pane: 0x01..=0x04, original: 0x00..=0x01 } "04 01";
    73 wo PaneBlank "xe" "FF" { pane: 0x01..=0x04, state: 0x00..=0x01 } "04 01";
    73 rw AlwaysOff "sn 0D" "FF" { value: 0x00..=0x01 } "01";
    73 rw Freeze "kx" "FF" { value: 0x00..=0x01 } "01";
    73 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    73 rw WirelessWake "sn 90" "FF" { value: 0x00..=0x01 } "01";
    73 rw HdmiIt "sn 99" "FF" { value: 0x00..=0x01 } "01";
    74 wo Weekly "sn 9A" "FF" { weekday: 0x01..=0x07, on_hour: 0x00..=0x17, on_minute: 0x00..=0x3B, off_hour: 0x00..=0x17, off_minute: 0x00..=0x3B } "07 17 3B 17 3B";
    74 wo Holiday "sn 9B" "FF" { since_2010: 0x00..=0xFE, month: 0x01..=0x0C, day: 0x01..=0x1F, duration: 0x01..=0x07, repeat: 0x01..=0x02, basis: 0x01..=0x02 } "FE 0C 1F 07 02 02";
    74 wo SingleHoliday "sn 9B" "FF" { since_2010: 0x00..=0xFE, month: 0x01..=0x0C, day: 0x01..=0x1F, duration: 0x01..=0x07, repeat: 0x00 } "FE 0C 1F 07 00";
    75 rw Upnp "sn 9C" "FF" { value: 0x00..=0x01 } "01";
    75 rw DashboardLock "sn 9D" "FF" { value: 0x00..=0x01 } "01";
    75 rw UsbLock "sn 9E" "FF" { value: 0x00..=0x01 } "01";
    75 rw WifiLock "sn 9F" "FF" { value: 0x00..=0x01 } "01";
    76 rw ScreenShareLock "sn A0" "FF" { value: 0x00..=0x01 } "01";
    76 wo StorageBackup "sn A1" "FF" { value: 0x00|0x02..=0x03 } "00";
    76 rw AnalogAudio "sn A2" "FF" { value: 0x00..=0x01 } "01";
    76 rw BootLogo "sn A3" "FF" { value: 0x00..=0x01 } "01";
    76 rw SoftAp "sn A4" "FF" { value: 0x00..=0x01 } "01";
    76 wo AutoBackup "sn A1" "FF" { mode: 0x01, interval: 0x01..=0x04 } "01 04";
    77 rw NaturalSize "sn A5" "FF" { value: 0x00..=0x64 } "64";
    77 wo Play "sn A8" "FF" { value: 0x01 } "01";
    77 rw NoSignalImage "sn A9" "FF" { value: 0x00..=0x01 } "01";
    77 rw AudioOut "sn AA" "FF" { value: 0x00..=0x02 } "02";
    77 wo ClearNoise "sn A6" "FF" { value: 0x01 } "01";
    78 rw DpmWake "sn 0B" "FF" { value: 0x00..=0x01 } "01";
    78 ro FanStatus "dw" "FF" { normal: 0x00..=0x01, faults: 0x00..=0x0A } "00 0A";
    78 wo ApplyAll "sn 52" "FF" { value: 0x01 } "01";
    62 wo Key "mc" "FF" { code: 0x02..=0x03|0x06..=0x09|0x0B|0x10..=0x19|0x28|0x32|0x3F..=0x41|0x43..=0x44|0x4D|0x5B|0x5F|0x61|0x63|0x71..=0x72|0x79|0x7B..=0x7C|0x7E|0x95..=0x97|0x99|0xC4..=0xC5|0xDC|0xE0..=0xE1 } "08";
}
include!("common.rs");
fn priority_port(v: u8) -> bool {
    matches!(v,0x60|0x70|0x90..=0x92|0x95..=0x98|0xc0)
}
/// Change four-digit PIN. LG webOS 3.2 Digital Signage p.77.
pub fn change_pin(old: [u8; 4], new: [u8; 4]) -> Result<Request<()>> {
    pin(old, new, MAX_ID)
}
/// Weekly on/off timer by weekday. LG webOS 3.2 Digital Signage p.74.
pub fn weekly_at(slot: Slot) -> Result<Request<Weekly>> {
    Ok(Request::new(
        "sn 9A",
        format!("F{} FF", slot.index(7)?),
        |s| Weekly::parse(s.get(2..).ok_or(Error::InvalidReply)?),
        false,
        MAX_ID,
    ))
}
/// Delete weekly entries. LG webOS 3.2 Digital Signage p.74.
pub fn delete_weekly(target: Delete) -> Result<Request<()>> {
    Ok(Request::new(
        "sn 9A",
        format!("{:02X}", target.code(7)?),
        |_| Ok(()),
        true,
        MAX_ID,
    ))
}
