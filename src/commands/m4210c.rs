//! [LG M4210C-BA owner’s manual (manualsdir viewer pages)](https://www.manualsdir.com/manuals/387010/lg-m4210c-ba.html?page=42).
//! The [M3701C-BA manual](https://www.manualsdir.com/manuals/387530/lg-m3701c-ba.html?page=44)
//! prints the same section two viewer pages later and omits ISM value 3.
//! Command 05 maps 0 to mute on (volume off), so `AudioEnabled` 1 means sound on.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG M4210C-BA owner’s manual (manualsdir viewer pages)"
    };
}
framing!(9600, false, "", "dd");
records! {
    44 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    44 rw Input "kb" "FF" { value: 0x02|0x04..=0x09 } "09";
    45 rw Aspect "kc" "FF" { value: 0x01..=0x09 } "09";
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
    51 ro Abnormal "kz" "FF" { value: 0x00..=0x04|0x06|0x08..=0x09 } "06";
    51 rw Ism "jp" "FF" { value: 0x01..=0x04|0x08 } "03";
    52 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    52 wo Key "mc" "FF" { code: 0x00..=0x03|0x08..=0x09|0x0B|0x0E|0x10..=0x19|0x43..=0x44|0x5A..=0x5B|0x6E|0x76..=0x77|0x79|0x98..=0x99|0xAF|0xBF|0xC4..=0xC6|0xD4..=0xD5|0xD7 } "D7";
    53 rw TileMode "dd" "FF" { value: 0x00|0x12..=0x14|0x21..=0x24|0x31..=0x34|0x41..=0x44 } "44";
    54 rw TileWidth "dg" "FF" { value: 0x00..=0x64 } "64";
    54 rw TileHeight "dh" "FF" { value: 0x00..=0x64 } "64";
    55 rw TileId "di" "FF" { value: 0x00..=0x10 } "10";
    56 ro Temperature "dn" "FF" { value: 0x00..=0xFF } "FF";
    56 ro Lamp "dp" "FF" { value: 0x00..=0x01 } "01";
}
#[doc=concat!("Elapsed hours (dl), ",source!(),", p. 55.")]
pub fn elapsed() -> Request<u64> {
    Request::new("dl", "FF".into(), variable::number, false, MAX_ID)
}
