//! [LG Monitor Signage M4214C owner’s manual (PDF pages)](https://gscs-b2c.lge.com/downloadFile?fileId=KROWM000266292.pdf).
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG Monitor Signage M4214C owner’s manual (PDF pages)"
    };
}
framing!(9600, false, "", "dd");
records! {
    56 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    56 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    56 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    56 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    56 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    56 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    56 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    56 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    56 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    56 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    56 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    56 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    56 ro Abnormal "kz" "FF" { value: 0x00..=0x04|0x08..=0x09 } "04";
    56 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    56 rw Input "kb" "FF" { value: 0x02|0x04|0x07..=0x09 } "02";
    56 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04|0x06..=0x07|0x09|0x0B|0x10..=0x1F } "02";
    56 rw ColorTemperature "ku" "FF" { value: 0x00..=0x02 } "02";
    56 rw Ism "jp" "FF" { value: 0x01|0x02|0x04|0x08 } "01";
    56 wo Key "mc" "FF" { code: 0x02..=0x03|0x06..=0x09|0x0B|0x10..=0x19|0x28|0x40..=0x41|0x43..=0x44|0x4D|0x5B|0x61|0x63|0x71..=0x72|0x76..=0x77|0x79|0x7B|0x8E..=0x8F|0x95|0x99|0xAF|0xB0..=0xB1|0xBA|0xC4..=0xC5|0xE0..=0xE1|0x5A|0xBF|0xD5|0xC6 } "08";
    56 rw TileMode "dd" "FF" { value: 0x00|0x11..=0x15|0x21..=0x25|0x31..=0x35|0x41..=0x45|0x51..=0x55 } "00";
    56 rw TileWidth "dg" "FF" { value: 0x00..=0x64 } "64";
    56 rw TileHeight "dh" "FF" { value: 0x00..=0x64 } "64";
    56 rw TileId "di" "FF" { value: 0x00..=0x19 } "19";
    56 rw NaturalMode "dj" "FF" { value: 0x00..=0x01 } "01";
    56 rw PictureMode "dx" "FF" { value: 0x00..=0x06 } "06";
    56 ro FanStatus "dw" "FF" { value: 0x00..=0x02 } "02";
    56 ro Temperature "dn" "FF" { value: 0x00..=0xFF } "FF";
    56 rw AutoVolume "du" "FF" { value: 0x00..=0x01 } "01";
    56 rw Speaker "dv" "FF" { value: 0x00..=0x01 } "01";
    56 rw TileX "de" "FF" { value: 0x00..=0x14 } "14";
    56 rw TileY "df" "FF" { value: 0x00..=0x14 } "14";
    56 rw SoundMode "dy" "FF" { value: 0x01..=0x05 } "05";
    56 ro Lamp "dp" "FF" { value: 0x00..=0x02 } "02";
    56 rw Clock "fa" "FF FF FF" { weekday: 0x00..=0x06, hour: 0x00..=0x17, minute: 0x00..=0x3B } "06 17 3B";
    56 wo TimerOn "fd" "FF" { days: 0x01..=0x80, hour: 0x00..=0x17, minute: 0x00..=0x3B } "3F 02 03";
    56 wo TimerOff "fe" "FF" { days: 0x01..=0x80, hour: 0x00..=0x17, minute: 0x00..=0x3B } "3F 02 03";
    57 wo TimerInput "fu" "FF" { slot: 0xF1..=0xF4, port: 0x02|0x04|0x07..=0x09 } "F4 02";
    57 rw Sleep "ff" "FF" { value: 0x00..=0x08 } "08";
    57 rw AutoSleep "fg" "FF" { value: 0x00..=0x01 } "01";
    57 rw PowerOnDelay "fh" "FF" { value: 0x00..=0x64 } "64";
    57 rw Language "fi" "FF" { value: 0x00..=0x09 } "09";
    57 rw Dpm "fj" "FF" { value: 0x00..=0x01 } "01";
    57 wo Reset "fk" "FF" { value: 0x00..=0x02 } "02";
    57 rw PowerSaving "fl" "FF" { value: 0x00..=0x03 } "03";
    82 rw PowerSavingAlternate "fI" "FF" { value: 0x00..=0x03 } "03";
    57 rw PowerIndicator "fo" "FF" { value: 0x00..=0x01 } "01";
    57 rw ExternalInput "xb" "FF" { value: 0x20|0x40|0x60|0x90|0xA0 } "20";
    57 rw Logo "fp" "FF" { value: 0x00..=0x01 } "01";
}
include!("diagnostics.rs");
const SLOTS: u8 = 4;
include!("indexed.rs");
