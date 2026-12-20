//! [LG MiniBeam PW1500G/PW1000G DLP projector owner’s manual (P/No SAC37034629, 1803-REV03)](https://gscs-b2c.lge.com/open/downloadFile?fileId=3OtJSxVKEl1NRWYplgsZw).
//! External Control Device Setup, pp.108–121 (printed and PDF pages match),
//! with IR key codes on pp.106–107. Set IDs 1–99, sent as 00H–63H (p.111).
//! The only NG code listed is 00 (p.112). The 3D ACK carries the Set ID
//! and all three data bytes (p.120).
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG MiniBeam PW1500G/PW1000G owner’s manual"
    };
}
framing!(9600, false, "", "");
records! {
    113 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    113 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04|0x06|0x08..=0x09|0x10..=0x1F } "1F";
    114 rw ScreenMute "kd" "FF" { value: 0x00..=0x01|0x10 } "10";
    114 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    114 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    115 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    115 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    115 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    116 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    116 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    116 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    117 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    117 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    118 rw ColorTemperature "ku" "FF" { value: 0x00..=0x02|0x04 } "04";
    118 wo Equalizer "jv" "FF" { value: 0x00..=0x14|0x20..=0x34|0x40..=0x54|0x60..=0x74|0x80..=0x94 } "14";
    119 wo Key "mc" "FF" { code: 0x00..=0x03|0x06..=0x07|0x09|0x28|0x40..=0x41|0x43..=0x45|0x5B|0x61|0x63|0x71..=0x72|0x79|0x7C|0x84|0x8E..=0x8F|0x92|0xA4..=0xA5|0xAD|0xB0..=0xB1|0xBA|0xBC|0xEF } "AD";
    119 rw EnergySaving "np" "FF" { value: 0x00..=0x02 } "02";
    119 rw Input "xb" "FF" { value: 0x20|0x40|0x60|0x90 } "90";
    120 wo ThreeD "xt" "FF" { mode: 0x00..=0x02, layout: 0x00..=0x01|0x03, order: 0x00..=0x01 } "00 03 01";
    121 wo ThreeDOrder "xv" "FF" { value: 0x00..=0x01 } "01";
    121 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
}

impl Equalizer {
    /// Pack band 1–5 into the top three bits and step 0–20 into the low five
    /// (p.118).
    pub fn new(band: u8, step: u8) -> Result<Self> {
        if !(1..=5).contains(&band) || step > 20 {
            return Err(Error::InvalidField("equalizer"));
        }
        Ok(Self {
            value: (band - 1) << 5 | step,
        })
    }
}
