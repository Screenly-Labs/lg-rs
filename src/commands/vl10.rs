//! [LG Monitor Signage 47VL10 owner’s manual](https://archive.org/download/manualsonline-id-055497d2-c2bb-47e1-bf37-dbbcb5c339a8/055497d2-c2bb-47e1-bf37-dbbcb5c339a8.pdf).
//! Controlling the Multiple Product, pp.35–46, IR codes p.47. Set IDs follow
//! the protocol range 01H–63H on p.38.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG Monitor Signage 47VL10 owner’s manual"
    };
}
framing!(9600, false, "", "");
records! {
    39 wo Power "ka" "FF" { value: 0x00..=0x01 } "01";
    39 ro PowerStatus "ka" "FF" { value: 0x00..=0x01|0x09 } "09";
    39 rw Input "kb" "FF" { value: 0x02|0x07..=0x09 } "09";
    39 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04..=0x07|0x09 } "07";
    39 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    39 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    39 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    40 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    40 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    40 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    40 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    40 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    40 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    41 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    41 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    41 rw ColorTemperature "ku" "FF" { value: 0x00..=0x03 } "03";
    41 ro Abnormal "kz" "FF" { value: 0x00..=0x04|0x08..=0x09 } "09";
    41 rw Ism "jp" "FF" { value: 0x01|0x02|0x04|0x08|0x10 } "10";
    41 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    42 wo Key "mc" "FF" { code: 0x00..=0x03|0x08..=0x09|0x0B|0x0E|0x10..=0x19|0x43..=0x44|0x5A..=0x5B|0x6E|0x76..=0x77|0x79|0x98..=0x99|0xAF|0xC4..=0xC6|0xD5 } "08";
    42 rw TileMode "dd" "FF" { value: 0x00|0x11..=0x15|0x21..=0x25|0x31..=0x35|0x41..=0x45|0x51..=0x55 } "55";
    42 rw TileX "de" "FF" { value: 0x00..=0x64 } "64";
    42 rw TileY "df" "FF" { value: 0x00..=0x64 } "64";
    42 rw TileWidth "dg" "FF" { value: 0x00..=0x64 } "64";
    42 rw TileHeight "dh" "FF" { value: 0x00..=0x64 } "64";
    42 rw TileId "di" "FF" { value: 0x00..=0x19 } "19";
    43 rw NaturalMode "dj" "FF" { value: 0x00..=0x01 } "01";
    43 rw PictureMode "dx" "FF" { value: 0x00..=0x06 } "06";
    43 rw SoundMode "dy" "FF" { value: 0x00..=0x06 } "06";
    43 ro FanStatus "dw" "FF" { value: 0x00..=0x02 } "02";
    43 ro Temperature "dn" "FF" { value: 0x00..=0xFF } "FF";
    44 ro Lamp "dp" "FF" { value: 0x00..=0x01 } "01";
    44 rw AutoVolume "du" "FF" { value: 0x00..=0x01 } "01";
    44 rw Speaker "dv" "FF" { value: 0x00..=0x01 } "01";
    44 rw Sleep "ff" "FF" { value: 0x00..=0x08 } "08";
    44 rw AutoSleep "fg" "FF" { value: 0x00..=0x01 } "01";
    44 rw PowerOnDelay "fh" "FF" { value: 0x00..=0x64 } "64";
    45 rw Language "fi" "FF" { value: 0x00..=0x09 } "09";
    45 rw Dpm "fj" "FF" { value: 0x00..=0x01 } "01";
    45 wo Reset "fk" "FF" { value: 0x00..=0x02 } "02";
    45 rw PowerSaving "fl" "FF" { value: 0x00..=0x03 } "03";
    45 rw PowerIndicator "fo" "FF" { value: 0x00..=0x01 } "01";
    45 rw HorizontalPosition "fq" "FF" { value: 0x00..=0x64 } "64";
    45 rw VerticalPosition "fr" "FF" { value: 0x00..=0x64 } "64";
    46 rw Width "fs" "FF" { value: 0x00..=0x64 } "64";
    46 rw Height "ft" "FF" { value: 0x00..=0x64 } "64";
    46 rw ExternalInput "xb" "FF" { value: 0x20|0x60|0x90|0xA0 } "A0";
}
include!("diagnostics.rs");
