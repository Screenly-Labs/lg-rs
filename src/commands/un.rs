//! [LG UN560H/570H MFL71998202](https://content.etilize.com/User-Manual/1077421599.pdf), External Control Device Setup.
use super::*;
const MAX_ID: u16 = 1000;
macro_rules! source {
    () => {
        "LG UN560H/570H MFL71998202, External Control Device Setup"
    };
}
framing!(9600, false, "", "");
records! {
    28 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    28 rw Aspect "kc" "FF" {value:1|2|6|9} "09";
    29 rw ScreenMute "kd" "FF" { value: 0x00..=0x01|0x10 } "01";
    29 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    29 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    29 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    29 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    29 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    30 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    30 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    30 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    30 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    30 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    30 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    31 rw EnergySaving "jq" "FF" { value: 0x00..=0x05 } "05";
    31 wo Equalizer "jv" "FF" { value: 0x00..=0x14|0x20..=0x34|0x40..=0x54|0x60..=0x74|0x80..=0x94 } "14";
    31 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    32 rw ChannelAdd "mb" "FF" { value: 0x00..=0x01 } "01";
    32 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    32 wo Tune "ma" "FF" { high: 0x00..=0x27, low: 0x00..=0xFF, source: 0x00|0x10|0x20|0x40|0x50|0x80|0x90|0xA0 } "03 E8 40" where |v:&Tune| u16::from_be_bytes([v.high,v.low])<=9999;
    33 rw Input "xb" "FF" { value: 0x00..=0x03|0x10..=0x13|0x20..=0x23|0x40..=0x43|0x60..=0x63|0x90..=0x93 } "03";
    34 rw FailOver "mi" "FF" { value: 0x00..=0x02 } "02";
    33 wo BlockAtsc "md" "FF" { physical: 0x00..=0xFF, major_high: 0x00..=0x27, major_low: 0x00..=0xFF, minor_high: 0x00..=0x27, minor_low: 0x00..=0xFF, source: 0x02|0x06|0x0B, block: 0x00..=0x01 } "12 00 01 00 01 06 01" where |v:&BlockAtsc| u16::from_be_bytes([v.major_high,v.major_low])<=9999 && u16::from_be_bytes([v.minor_high,v.minor_low])<=9999;
    24 wo Key "mc" "FF" {code:0x10..=0x19|0x00|0x01|0x02|0x03|0x06|0x07|0x08|0x09|0x0B|0x0C|0x0E|0x1A|0x28|0x39|0x40|0x41|0x43|0x44|0x4C|0x5B|0x60|0x61|0x63|0x71|0x72|0x7C|0x7E|0x8E|0x8F|0x91|0xAA|0xAB|0xB0|0xB1|0xBA|0xC0|0xC1|0xC2|0xC3|0xDC} "08";
    35 wo Play "sn A8" "FF" {value:1} "01";
}
/// Fail Over Input Select, LG UN560H/570H MFL71998202 pp.34–35.
pub fn priorities(inputs: &[u8]) -> Result<Request<Vec<u8>>> {
    if inputs.is_empty() || !inputs.iter().all(|v| matches!(v,0x20..=0x22|0x90..=0x93)) {
        return Err(Error::InvalidField("priority input"));
    }
    Ok(Request::new(
        "mj",
        pack(inputs, " "),
        variable::list,
        true,
        MAX_ID,
    ))
}
