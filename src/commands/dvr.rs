//! [LG 50PC1DR/50PC1DRA owner’s manual 38289U0512E Rev D (PDF pages)](https://www.lg.com/us/support/products/documents/38289U0512Een_RevD.pdf).
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG 50PC1DR/50PC1DRA owner’s manual 38289U0512E Rev D (PDF pages)"
    };
}
framing!(9600, true, "", "");
records! {
    135 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    135 rw Aspect "kc" "FF" { value: 0x01..=0x06|0x10..=0x1F } "06";
    135 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    135 rw AudioMute "ke" "FF" { value: 0x00..=0x01 } "01";
    135 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    135 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    135 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    135 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    136 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    136 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    136 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    136 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    136 rw Treble "kr" "FF" { value: 0x00..=0x64 } "64";
    136 rw Bass "ks" "FF" { value: 0x00..=0x64 } "64";
    136 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    135 rw Input "kb" "FF" { value: 0x00..=0x09 } "09";
    136 rw Pip "kn" "FF" { value: 0x00..=0x02|0x05 } "02";
    136 rw PipPosition "kq" "FF" { value: 0x00..=0x03 } "03";
    136 rw ColorTemperature "ku" "FF" { value: 0x00..=0x03 } "03";
    137 rw Red "kv" "FF" { value: 0x00..=0xC8 } "C8";
    137 rw Green "kw" "FF" { value: 0x00..=0xC8 } "C8";
    137 rw Blue "k$" "FF" { value: 0x00..=0xC8 } "C8";
    137 rw PipInput "ky" "FF" { value: 0x00..=0x03 } "03";
    137 rw Ism "jp" "FF" { value: 0x01|0x02|0x04|0x08 } "01";
    137 rw LowPower "jq" "FF" { value: 0x00..=0x01 } "01";
    137 rw OrbiterTime "jr" "FF" { value: 0x01..=0xFE } "FE";
    137 rw OrbiterPixels "js" "FF" { value: 0x01..=0x03 } "03";
    138 rw ChannelAdd "mb" "FF" { value: 0x00..=0x01 } "01";
    138 rw ExternalInput "xb" "FF" { value: 0x00..=0x01|0x10..=0x11|0x20..=0x21|0x40..=0x41|0x50|0x60|0x90..=0x91 } "01";
    138 rw ExternalPipInput "xy" "FF" { value: 0x00..=0x01|0x10..=0x11|0x20..=0x21 } "01";
    138 wo Key "mc" "FF" { code: 0x00..=0x03|0x06..=0x0B|0x0E|0x10..=0x1A|0x1E|0x39|0x40..=0x41|0x43..=0x44|0x4C..=0x4D|0x52|0x5A..=0x5B|0x60..=0x61|0x63|0x70..=0x72|0x76..=0x77|0x79|0x7C..=0x7D|0x8E..=0x8F|0x90|0x92|0x9E|0xA9..=0xAA|0xAF|0xB0..=0xB3|0xBA|0xBD|0xBF|0xC4..=0xC6|0xCB..=0xCC|0xD0|0xD4..=0xD7 } "08";
}

/// Tune a main or sub picture. LG 50PC1DR/50PC1DRA manual, PDF pp.137–138.
/// The acknowledgement omits the attribute byte. Bit 4 is reserved.
pub fn tune(
    physical: u8,
    major: u16,
    minor: u16,
    attribute: u8,
) -> Result<Request<(u8, u16, u16)>> {
    if attribute & 0x1f > 6 {
        return Err(Error::InvalidField("channel attribute"));
    }
    let [a, b] = major.to_be_bytes();
    let [c, d] = minor.to_be_bytes();
    Ok(Request::new(
        "ma",
        pack(&[physical, a, b, c, d, attribute], " "),
        |s| {
            let [p, a, b, c, d] = unpack(s)?;
            Ok((p, u16::from_be_bytes([a, b]), u16::from_be_bytes([c, d])))
        },
        false,
        MAX_ID,
    ))
}
