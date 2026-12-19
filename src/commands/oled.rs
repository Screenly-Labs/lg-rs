//! [LG OLED TV Safety and Reference MFL72107202 (2024)](https://gscs-b2c.lge.com/open/downloadFile?fileId=nzKZU7xsxNxjHyQj5WjA).
use super::*;
const MAX_ID: u16 = 1000;
macro_rules! source {
    () => {
        "LG OLED TV Safety and Reference MFL72107202 (2024)"
    };
}
framing!(9600, false, "", "");
records! {
    30 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    30 rw Aspect "kc" "FF" { value: 0x01|0x02|0x06|0x09 } "01";
    31 rw ScreenMute "kd" "FF" { value: 0x00..=0x01|0x10 } "01";
    31 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    31 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    31 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    31 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    31 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    32 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    32 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    32 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    32 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    32 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    32 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    33 rw EnergySaving "jq" "FF" { value: 0x00..=0x05 } "05";
    33 wo Equalizer "jv" "FF" { value: 0x00..=0x14|0x20..=0x34|0x40..=0x54|0x60..=0x74|0x80..=0x94 } "14";
    33 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    34 rw ChannelAdd "mb" "FF" { value: 0x00..=0x01 } "01";
    34 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    34 wo Tune "ma" "FF" { high: 0x00..=0x27, low: 0x00..=0xFF, source: 0x00|0x10|0x20|0x40|0x50|0x80|0x90|0xA0 } "03 E8 40" where |v:&Tune| u16::from_be_bytes([v.high,v.low])<=9999;
    35 rw Input "xb" "FF" { value: 0x00..=0x03|0x10..=0x13|0x20..=0x23|0x40..=0x43|0x60..=0x63|0x90..=0x93 } "03";
    36 rw FailOver "mi" "FF" { value: 0x00..=0x02 } "02";
    36 wo BlockDvb "md" "FF" { physical: 0x00..=0xFF, high: 0x00..=0x27, low: 0x00..=0xFF, source: 0x10|0x20|0x40|0x50|0x90|0xA0, block: 0x00..=0x01 } "1E 03 20 10 01" where |v:&BlockDvb| u16::from_be_bytes([v.high,v.low])<=9999;
    35 wo BlockAtsc "md" "FF" { physical: 0x00..=0xFF, major_high: 0x00..=0x27, major_low: 0x00..=0xFF, minor_high: 0x00..=0x27, minor_low: 0x00..=0xFF, source: 0x02|0x06|0x0B, block: 0x00..=0x01 } "12 00 01 00 01 06 01" where |v:&BlockAtsc| u16::from_be_bytes([v.major_high,v.major_low])<=9999 && u16::from_be_bytes([v.minor_high,v.minor_low])<=9999;
    34 wo Key "mc" "FF" { code: 0x00..=0x03|0x06..=0x09|0x0B..=0x0C|0x10..=0x19|0x20..=0x21|0x28|0x39|0x40..=0x41|0x43..=0x44|0x4C|0x61|0x63|0x71..=0x72|0x7C|0xAA..=0xAB } "08";
}

/// Fail-over priority list (mj). LG OLED Safety and Reference MFL72107202 p.36.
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
