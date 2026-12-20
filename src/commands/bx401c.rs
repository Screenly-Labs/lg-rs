//! [LG BX401C DLP projector owner’s manual (Projector Central PDF)](https://www.projectorcentral.com/pdf/projector_manual_5402.pdf).
//! Set ID and RS-232C, PDF pp.32–36 (printed pages are the same), with IR
//! key codes on p.36. Set IDs 1–99, communication 9600 bps 8N1 (pp.32, 34).
//! The section matches BX501B except that `xb` has no S-Video and the key
//! table adds Lamp Mode (68) and Sleep (0E). The `mc` ACK diagram shows
//! `[b]` (p.36). The codec expects `c`.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG BX401C DLP projector owner’s manual"
    };
}
framing!(9600, true, "", "");
records! {
    34 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    34 rw Aspect "kc" "FF" { value: 0x01..=0x02 } "02";
    35 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    35 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    35 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    35 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    35 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    35 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    35 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    35 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    35 rw ColorTemperature "ku" "FF" { value: 0x00..=0x03 } "03";
    36 rw RedGain "jw" "FF" { value: 0x00..=0x64 } "64";
    36 rw GreenGain "jy" "FF" { value: 0x00..=0x64 } "64";
    36 rw BlueGain "jz" "FF" { value: 0x00..=0x64 } "64";
    36 rw LowPower "jq" "FF" { value: 0x00..=0x01 } "01";
    36 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    36 rw ExternalInput "xb" "FF" { value: 0x20|0x60..=0x61|0x80 } "80";
    36 wo Key "mc" "FF" { code: 0x02..=0x03|0x0E|0x26|0x40..=0x41|0x43..=0x44|0x4D..=0x4F|0x5B|0x5C|0x68..=0x69|0x6E|0x79|0x84|0x92|0xA4|0xAD|0xBC|0xEF } "AD";
}
