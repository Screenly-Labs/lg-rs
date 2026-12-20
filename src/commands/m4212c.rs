//! [LG M3202C/M3702C/M4212C owner’s manual 3840TRL098E (manualsdir viewer pages)](https://www.manualsdir.com/manuals/386628/lg-m3202c-ba.html?page=41).
//! Command 05 maps 0 to mute on (volume off), so `AudioEnabled` 1 means sound on.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG M3202C/M3702C/M4212C owner’s manual 3840TRL098E (manualsdir viewer pages)"
    };
}
framing!(9600, false, "", "dd");
records! {
    44 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    44 rw Input "kb" "FF" { value: 0x02|0x04..=0x05|0x07..=0x09 } "05";
    45 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04..=0x07|0x09 } "09";
    45 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    46 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    46 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    47 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    47 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    48 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    48 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    49 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    49 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    49 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    50 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    50 rw ColorTemperature "ku" "FF" { value: 0x00..=0x03 } "03";
    51 ro Abnormal "kz" "FF" { value: 0x00..=0x04|0x08..=0x09 } "09";
    51 rw Ism "jp" "FF" { value: 0x01|0x02|0x04|0x08|0x10 } "10";
    52 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    52 wo Key "mc" "FF" { code: 0x00..=0x03|0x08..=0x09|0x0B|0x0E|0x10..=0x19|0x43..=0x44|0x5A..=0x5B|0x6E|0x76..=0x77|0x79|0x98..=0x99|0xAF|0xBF|0xC4..=0xC6|0xD4..=0xD5 } "D5";
    53 rw TileMode "dd" "FF" { value: 0x00|0x12..=0x15|0x21..=0x25|0x31..=0x35|0x41..=0x45|0x51..=0x55 } "55";
    54 rw TileWidth "dg" "FF" { value: 0x00..=0x64 } "64";
    54 rw TileHeight "dh" "FF" { value: 0x00..=0x64 } "64";
    55 rw TileId "di" "FF" { value: 0x00..=0x19 } "19";
    55 rw NaturalMode "dj" "FF" { value: 0x00..=0x01 } "01";
    56 ro Temperature "dn" "FF" { value: 0x00..=0xFF } "FF";
    56 ro Lamp "dp" "FF" { value: 0x00..=0x01 } "01";
    57 rw AutoVolume "du" "FF" { value: 0x00..=0x01 } "01";
    57 rw Speaker "dv" "FF" { value: 0x00..=0x01 } "01";
    58 rw Clock "fa" "FF FF FF" { weekday: 0x00..=0x06, hour: 0x00..=0x17, minute: 0x00..=0x3B } "06 17 3B";
    59 ro ReadDaysOn "fb" "FF FF" { flag: 0x00|0xFF, mask: 0x00..=0xFF } "FF 01";
    59 ro ReadDaysOff "fc" "FF FF" { flag: 0x00|0xFF, mask: 0x00..=0xFF } "FF 01";
    59 wo DaysOn "fb" "FF" { write_flag: 0x00, mask: 0x00..=0xFF } "00 FF";
    59 wo DaysOff "fc" "FF" { write_flag: 0x00, mask: 0x00..=0xFF } "00 FF";
    60 wo TimerOn "fd" "FF" { weekday: 0x00..=0x07, hour: 0x00..=0x17, minute: 0x00..=0x3B } "07 17 3B";
    61 wo TimerOff "fe" "FF" { weekday: 0x00..=0x07, hour: 0x00..=0x17, minute: 0x00..=0x3B } "07 17 3B";
    62 rw Sleep "ff" "FF" { value: 0x00..=0x08 } "08";
    62 rw AutoSleep "fg" "FF" { value: 0x00..=0x01 } "01";
    63 rw PowerOnDelay "fh" "FF" { value: 0x00..=0x64 } "64";
    63 rw Language "fi" "FF" { value: 0x00..=0x09 } "09";
    64 rw Dpm "fj" "FF" { value: 0x00..=0x01 } "01";
    64 wo Reset "fk" "FF" { value: 0x00..=0x02 } "02";
    65 rw ExternalInput "xb" "FF" { value: 0x20|0x40..=0x41|0x60|0x90|0xA0 } "41";
}
#[doc=concat!("Elapsed hours (dl), ",source!(),", p. 55.")]
pub fn elapsed() -> Request<u64> {
    Request::new("dl", "FF".into(), variable::number, false, MAX_ID)
}
#[doc=concat!("Software version (fz), ",source!(),", p. 65.")]
pub fn software_version() -> Request<String> {
    Request::new("fz", "FF".into(), variable::text, false, MAX_ID)
}
impl TimerOn {
    /// Read one day, Monday 0 through everyday 7 (p. 60).
    pub fn at(day: u8) -> Result<Request<Self>> {
        day_query(day, Self::CODE, Self::parse)
    }
}
impl TimerOff {
    /// Read one day, Monday 0 through everyday 7 (p. 61).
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
