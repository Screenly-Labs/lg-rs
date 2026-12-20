//! [LG DX630-JD projector owner’s manual (manualsdir viewer pages)](https://www.manualsdir.com/manuals/387685/lg-dx630-jd.html?page=32).
//! RS-232C, pp.32–36, with IR key codes on p.36. Set IDs 1–99 (p.34).
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG DX630-JD projector owner’s manual"
    };
}
framing!(9600, true, "", "");
records! {
    34 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    34 rw Input "kb" "FF" { value: 0x02..=0x04|0x07|0x09 } "09";
    34 rw Aspect "kc" "FF" { value: 0x01..=0x02 } "02";
    35 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    35 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    35 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    35 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    35 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    35 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    35 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    35 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    35 rw ColorTemperature "ku" "FF" { value: 0x00..=0x02|0x04 } "04";
    36 rw RedGain "jw" "FF" { value: 0x00..=0x64 } "64";
    36 rw GreenGain "jy" "FF" { value: 0x00..=0x64 } "64";
    36 rw BlueGain "jz" "FF" { value: 0x00..=0x64 } "64";
    36 rw LowPower "jq" "FF" { value: 0x00..=0x01 } "01";
    36 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    36 rw ExternalInput "xb" "FF" { value: 0x20|0x30|0x40|0x60|0x80 } "80";
    36 wo Key "mc" "FF" { code: 0x02..=0x03|0x0E|0x26|0x40..=0x41|0x43..=0x44|0x4D..=0x4F|0x5B|0x68..=0x6A|0x6E|0x79|0x84|0x92|0xA4|0xAD|0xBC|0xEF } "AD";
}
