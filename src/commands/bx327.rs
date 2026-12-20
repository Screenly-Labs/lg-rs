//! [LG BX327 DLP projector owner’s manual (Projector Central PDF)](https://www.projectorcentral.com/pdf/projector_manual_6082.pdf).
//! Set ID and RS-232C, PDF pp.31–36 (printed pages are the same), with IR
//! key codes on p.36. Set IDs 1–99, communication 9600 bps 8N1 (pp.31, 33).
//! The p.32 summary lists `ku` 0–3; the p.35 detail gives 0, 1, 2 and 4.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG BX327 DLP projector owner’s manual"
    };
}
framing!(9600, true, "", "");
records! {
    33 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    33 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04|0x06|0x09|0x10..=0x1F } "1F";
    34 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    34 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    34 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    34 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    34 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    34 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    35 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    35 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    35 rw ColorTemperature "ku" "FF" { value: 0x00..=0x02|0x04 } "04";
    35 rw EnergySaving "np" "FF" { value: 0x00..=0x01 } "01";
    35 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    35 rw ExternalInput "xb" "FF" { value: 0x20|0x40..=0x41|0x60..=0x61|0x90 } "90";
    36 wo Key "mc" "FF" { code: 0x00..=0x03|0x06..=0x07|0x09|0x0E|0x1E|0x26|0x28|0x40..=0x41|0x43..=0x45|0x5C|0x79|0x7C|0x84|0x92|0xA4|0xAD|0xBC|0xDC..=0xDD|0xEF } "AD";
}
