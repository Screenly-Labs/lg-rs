//! [LG AN110B-JD/AN110W-JD projector owner’s manual (manualsdir viewer pages)](https://www.manualsdir.com/manuals/166112/lg-an110b-jd-an110w-jd.html?page=36).
//! RS-232C, pp.36–40. Set IDs 01–99 (01H–63H), sent in hexadecimal (p.37).
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG AN110B-JD/AN110W-JD projector owner’s manual"
    };
}
framing!(115200, true, "", "");
records! {
    38 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    38 rw Input "kb" "FF" { value: 0x02..=0x04|0x06..=0x09 } "09";
    38 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04..=0x05|0x08 } "08";
    38 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    38 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    39 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    39 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    39 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    39 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    39 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    39 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    40 rw ColorTemperature "ku" "FF" { value: 0x00..=0x02 } "02";
    40 rw LowPower "jq" "FF" { value: 0x00..=0x01 } "01";
    40 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    40 rw ExternalInput "xb" "FF" { value: 0x20|0x30|0x40|0x50|0x60|0x70|0x80 } "80";
}
