//! [LG AU810PB/HU810PW DLP projector owner’s manual (P/NO SAC37813585, 2503-REV04)](https://gscs-b2c.lge.com/open/downloadFile?fileId=HLB6VkxsMdoGdKzgjPid2Q).
//! External Control Device Setup (section P/NO SAC37813587), section
//! pp.2–18 (PDF pp.164–180, PDF page = section page + 162), with IR key
//! codes on section pp.2–3. Set IDs 1–99, sent as 00H–63H (p.9). The only
//! NG code listed is 00 (p.10). The manual lists the RS-232C cable as an
//! optional extra for the AU810PB only (PDF p.18); the earlier revision
//! SAC37813584 (2012-REV00) has no External Control Device Setup section.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG AU810PB/HU810PW owner’s manual (section pages)"
    };
}
framing!(9600, false, "", "");
records! {
    11 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    12 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04..=0x06 } "06";
    13 rw ScreenMute "kd" "FF" { value: 0x00..=0x01|0x10 } "10";
    13 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    13 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    14 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    14 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    14 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    14 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    15 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    15 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    15 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    16 rw IrisMode "kn" "FF" { value: 0x00..=0x02 } "02";
    16 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    16 rw ColorTemperature "xu" "FF" { value: 0x00..=0x02 } "02";
    17 wo Equalizer "jv" "FF" { value: 0x00..=0x14|0x20..=0x34|0x40..=0x54|0x60..=0x74|0x80..=0x94 } "14";
    18 rw EnergySaving "jq" "FF" { value: 0x01..=0x03 } "03";
    18 wo Key "mc" "FF" { code: 0x02..=0x03|0x06..=0x09|0x0B|0x0E|0x10..=0x19|0x28|0x40..=0x45|0x5B|0x61|0x63|0x71..=0x72|0x79|0x7C|0x7E|0x8E..=0x8F|0xAA|0xB0..=0xB1|0xBA..=0xBB } "08";
    18 rw Input "xb" "FF" { value: 0x90..=0x92 } "92";
}

impl Equalizer {
    /// Pack band 1–5 into the top three bits and step 0–20 into the low five
    /// (section p.17).
    pub fn new(band: u8, step: u8) -> Result<Self> {
        if !(1..=5).contains(&band) || step > 20 {
            return Err(Error::InvalidField("equalizer"));
        }
        Ok(Self {
            value: (band - 1) << 5 | step,
        })
    }
}
