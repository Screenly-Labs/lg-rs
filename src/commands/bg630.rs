//! [LG BG630/BG650 projector owner’s manual (manualsdir viewer pages)](https://www.manualsdir.com/manuals/387514/lg-bg630.html?page=57).
//! Serial communication function, pp.57–65, with IR key codes on p.65.
//! Set IDs 1–99, sent as 01H–63H (p.58). The only NG code listed is 00.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG BG630/BG650 projector owner’s manual"
    };
}
framing!(9600, false, "", "");
records! {
    60 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    60 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04|0x06|0x09|0x10..=0x1F } "1F";
    60 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    61 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    61 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    61 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    61 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    62 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    62 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    62 rw KeyLock "km" "FF" { value: 0x00..=0x01 } "01";
    62 rw ColorTemperature "ku" "FF" { value: 0x00..=0x02|0x04 } "04";
    63 rw BlackLevel "nm" "FF" { value: 0x00..=0x01 } "01";
    63 rw EnergySaving "np" "FF" { value: 0x00..=0x01 } "01";
    63 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    63 rw Input "xb" "FF" { value: 0x20|0x40..=0x41|0x60..=0x61|0x90 } "90";
    64 wo Key "mc" "FF" { code: 0x00..=0x03|0x06..=0x07|0x09|0x0E|0x26|0x28|0x40..=0x41|0x43..=0x45|0x4D|0x52|0x5B|0x61|0x63|0x71..=0x72|0x79|0x7C|0x84|0x8E..=0x8F|0x92|0x95|0xA4|0xAD|0xB0..=0xB1|0xBA|0xBC|0xEF } "AD";
    64 rw PictureMode "ns" "FF" { value: 0x00..=0x07 } "07";
    64 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    64 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    64 rw MonitorOut "nr" "FF" { value: 0x00..=0x02 } "02";
}
