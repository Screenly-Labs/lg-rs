//! [LG LK59/LK61/LK62 MFL70380002, External Control Device Setup (section pages)](https://gscs-b2c.lge.com/open/downloadFile?fileId=JinguFbudRE6ET9fbc8OsQ).
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG LK59/LK61/LK62 MFL70380002, External Control Device Setup (section pages)"
    };
}
framing!(9600, false, "", "");
records! {
    7 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    7 rw Aspect "kc" "FF" { value: 0x01|0x02|0x04..=0x07|0x09|0x0B|0x10..=0x1F } "01";
    7 rw ScreenMute "kd" "FF" { value: 0x00..=0x01|0x10 } "01";
    7 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    7 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    7 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    7 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    7 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    8 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    8 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    8 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    8 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    8 rw Treble "kr" "FF" { value: 0x00..=0x64 } "64";
    8 rw Bass "ks" "FF" { value: 0x00..=0x64 } "64";
    8 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    8 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    9 rw EnergySaving "jq" "FF" { value: 0x00..=0x05 } "05";
    8 wo Equalizer "jv" "FF" { value: 0x00..=0x14|0x20..=0x34|0x40..=0x54|0x60..=0x74|0x80..=0x94 } "14";
    12 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    10 rw ChannelAdd "mb" "FF" { value: 0x00..=0x01 } "01";
    10 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    9 wo Tune "ma" "FF" { high: 0x00..=0x27, low: 0x00..=0xFF, source: 0x00|0x10|0x20|0x40|0x50|0x80|0x90|0xA0 } "03 E8 40" where |v:&Tune| u16::from_be_bytes([v.high,v.low])<=9999;
    8 rw Ism "jp" "FF" { value: 0x02|0x08|0x20 } "02";
    11 rw Input "xb" "FF" { value: 0x00..=0x04|0x10..=0x11|0x20..=0x21|0x40..=0x41|0x60|0x90..=0x93 } "04";
    10 wo TuneMajorMinor "ma" "FF" { physical: 0x00..=0xFF, major_high: 0x00..=0xFF, major_low: 0x00..=0xFF, minor_high: 0x00..=0xFF, minor_low: 0x00..=0xFF, source: 0x00..=0x02|0x06..=0x09|0x22|0x26|0x46 } "00 00 1E 00 03 22";
    11 wo ThreeD "xt" "FF" { mode: 0x00..=0x03, layout: 0x00..=0x05, order: 0x00..=0x01, depth: 0x00..=0x14 } "03 05 01 14";
    11 wo ThreeDOrder "xv" "FF" { option: 0x00, value: 0x00..=0x01 } "00 01";
    11 wo ThreeDDepth "xv" "FF" { option: 0x01, value: 0x00..=0x14 } "01 14";
    11 wo ThreeDViewpoint "xv" "FF" { option: 0x02, value: 0x00..=0x14 } "02 14";
    11 wo ThreeDColor "xv" "FF" { option: 0x06, value: 0x00..=0x01 } "06 01";
    11 wo ThreeDSound "xv" "FF" { option: 0x07, value: 0x00..=0x01 } "07 01";
    11 wo ThreeDNormal "xv" "FF" { option: 0x08, value: 0x00..=0x01 } "08 01";
    12 wo ThreeDGenre "xv" "FF" { option: 0x09, value: 0x00..=0x05 } "09 05";
    10 wo Key "mc" "FF" { code: 0x00..=0x03|0x06..=0x09|0x0B|0x0E..=0x1A|0x1E|0x20..=0x21|0x28|0x30|0x39|0x40..=0x45|0x4C|0x53|0x5B|0x60..=0x61|0x63|0x71..=0x72|0x79..=0x7A|0x7C|0x7E|0x8E..=0x8F|0x91|0x99|0x9B|0x9F|0xAA..=0xAB|0xB0..=0xB1|0xBA..=0xBB|0xBD|0xDC } "08";
}

impl Equalizer {
    /// Pack band 1–5 into the top three bits and step 0–20 into the low five.
    /// See the profile manual’s Equalizer (jv) bit table.
    pub fn new(band: u8, step: u8) -> Result<Self> {
        if !(1..=5).contains(&band) || step > 20 {
            return Err(Error::InvalidField("equalizer"));
        }
        Ok(Self {
            value: (band - 1) << 5 | step,
        })
    }
}
