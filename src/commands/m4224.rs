//! [LG Monitor Signage M4224C/F owner’s manual (PDF pages)](https://gscs-b2c.lge.com/downloadFile?fileId=KROWM000336852.pdf).
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG Monitor Signage M4224C/F owner’s manual (PDF pages)"
    };
}
framing!(9600, false, "", "dd");
records! {
    63 ro ReadDaysOn "fb" "FF FF" { flag:0|255, mask:0..=255 } "FF 01";
    63 ro ReadDaysOff "fc" "FF FF" { flag:0|255, mask:0..=255 } "FF 01";
    43 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    43 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    43 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    43 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    43 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    43 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    43 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    43 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    43 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    43 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    43 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    43 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    43 ro Abnormal "kz" "FF" { value: 0x00..=0x04|0x08..=0x09 } "04";
    43 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    43 rw Input "kb" "FF" { value: 0x02|0x04|0x07..=0x09 } "02";
    43 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04..=0x07|0x09 } "02";
    43 rw ColorTemperature "ku" "FF" { value: 0x00..=0x03 } "03";
    43 rw Ism "jp" "FF" { value: 0x01|0x02|0x04|0x08|0x10 } "01";
    43 wo Key "mc" "FF" { code: 0x00..=0x03|0x08|0x09|0x0B|0x0E|0x10..=0x19|0x43|0x44|0x5A|0x5B|0x6E|0x76..=0x77|0x79|0x98|0x99|0xAF|0xBF|0xC4..=0xC6|0xD5 } "08";
    43 rw TileMode "dd" "FF" { value: 0x00|0x11..=0x15|0x21..=0x25|0x31..=0x35|0x41..=0x45|0x51..=0x55 } "00";
    43 rw TileWidth "dg" "FF" { value: 0x00..=0x64 } "64";
    43 rw TileHeight "dh" "FF" { value: 0x00..=0x64 } "64";
    43 rw TileId "di" "FF" { value: 0x00..=0x19 } "19";
    43 rw NaturalMode "dj" "FF" { value: 0x00..=0x01 } "01";
    43 rw PictureMode "dx" "FF" { value: 0x00..=0x06 } "06";
    43 ro FanStatus "dw" "FF" { value: 0x00..=0x02 } "02";
    43 ro Temperature "dn" "FF" { value: 0x00..=0xFF } "FF";
    43 rw AutoVolume "du" "FF" { value: 0x00..=0x01 } "01";
    43 rw Speaker "dv" "FF" { value: 0x00..=0x01 } "01";
    43 rw TileX "de" "FF" { value: 0x00..=0x64 } "64";
    43 rw TileY "df" "FF" { value: 0x00..=0x64 } "64";
    43 rw SoundMode "dy" "FF" { value: 0x00..=0x06 } "06";
    43 ro Lamp "dp" "FF" { value: 0x00..=0x01 } "01";
    43 rw Clock "fa" "FF FF FF" { weekday: 0x00..=0x06, hour: 0x00..=0x17, minute: 0x00..=0x3B } "06 17 3B";
    63 wo DaysOn "fb" "FF" { write_flag: 0x00, mask: 0x00..=0xFF } "00 FF";
    63 wo DaysOff "fc" "FF" { write_flag: 0x00, mask: 0x00..=0xFF } "00 FF";
    43 wo TimerOn "fd" "FF" { weekday: 0x00..=0x07, hour: 0x00..=0x17, minute: 0x00..=0x3B } "07 17 3B";
    43 wo TimerOff "fe" "FF" { weekday: 0x00..=0x07, hour: 0x00..=0x17, minute: 0x00..=0x3B } "07 17 3B";
    44 wo TimerInput "fu" "FF" { weekday: 0x00..=0x07, port: 0x02|0x04|0x07..=0x09|0xFE } "07 02";
    43 rw Sleep "ff" "FF" { value: 0x00..=0x08 } "08";
    43 rw AutoSleep "fg" "FF" { value: 0x00..=0x01 } "01";
    43 rw PowerOnDelay "fh" "FF" { value: 0x00..=0x64 } "64";
    43 rw Language "fi" "FF" { value: 0x00..=0x09 } "09";
    43 rw Dpm "fj" "FF" { value: 0x00..=0x01 } "01";
    43 wo Reset "fk" "FF" { value: 0x00..=0x02 } "02";
    44 rw PowerSaving "fl" "FF" { value: 0x00..=0x03 } "03";
    69 rw PowerSavingAlternate "fI" "FF" { value: 0x00..=0x03 } "03";
    44 rw PowerIndicator "fo" "FF" { value: 0x00..=0x01 } "01";
    44 rw ExternalInput "xb" "FF" { value: 0x20|0x40|0x60|0x90|0xA0 } "20";
    44 rw HorizontalPosition "fq" "FF" { value: 0x00..=0x64 } "64";
    44 rw VerticalPosition "fr" "FF" { value: 0x00..=0x64 } "64";
    44 rw Width "fs" "FF" { value: 0x00..=0x64 } "64";
    44 rw Height "ft" "FF" { value: 0x00..=0x64 } "64";
}
include!("diagnostics.rs");
impl TimerOn {
    /// M4224C/F PDF p.64, Monday 0 through everyday 7.
    pub fn at(day: u8) -> Result<Request<Self>> {
        day_query(day, Self::CODE, Self::parse)
    }
}
impl TimerOff {
    /// M4224C/F PDF p.65, Monday 0 through everyday 7.
    pub fn at(day: u8) -> Result<Request<Self>> {
        day_query(day, Self::CODE, Self::parse)
    }
}
fn day_query<R>(day: u8, op: &'static str, parse: fn(&str) -> Result<R>) -> Result<Request<R>> {
    if day > 7 {
        return Err(Error::InvalidField("day"));
    }
    Ok(Request::new(
        op,
        format!("{day:02X} FF FF"),
        parse,
        false,
        MAX_ID,
    ))
}
