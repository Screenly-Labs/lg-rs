//! [LG DX540 DLP projector owner’s manual (Projector Central PDF)](https://www.projectorcentral.com/pdf/projector_manual_4199.pdf).
//! Set ID and RS-232C, PDF pp.30–34 (printed pages are the same), with IR
//! key codes on p.34. Set IDs 1–99, communication 9600 bps 8N1 (pp.30, 32).
//! The `mc` ACK diagram shows `[b]` (p.34). The codec expects `c`.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG DX540 DLP projector owner’s manual"
    };
}
framing!(9600, true, "", "");
records! {
    32 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    32 rw Input "kb" "FF" { value: 0x02..=0x04|0x07|0x09 } "09";
    32 rw Aspect "kc" "FF" { value: 0x01..=0x02 } "02";
    33 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    33 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    33 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    33 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    33 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    33 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    33 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    33 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    33 rw ColorTemperature "ku" "FF" { value: 0x00..=0x03 } "03";
    34 rw RedGain "jw" "FF" { value: 0x00..=0x64 } "64";
    34 rw GreenGain "jy" "FF" { value: 0x00..=0x64 } "64";
    34 rw BlueGain "jz" "FF" { value: 0x00..=0x64 } "64";
    34 rw LowPower "jq" "FF" { value: 0x00..=0x01 } "01";
    34 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    34 rw ExternalInput "xb" "FF" { value: 0x20|0x30|0x40|0x60|0x80 } "80";
    34 wo Key "mc" "FF" { code: 0x02..=0x03|0x43..=0x44|0x79|0x84|0x92|0xA4..=0xA5|0xAD|0xBC|0xEF } "AD";
}
