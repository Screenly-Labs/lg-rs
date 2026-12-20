//! [LG CF3DAT LCOS projector owner’s manual (manualsdir viewer pages)](https://www.manualsdir.com/manuals/388008/lg-cf3dat.html?page=43).
//! Serial communication function, pp.43–48, with IR key codes on p.48.
//! Set IDs 1–99, communication 9600 bps 8N1 (p.43). The Set ID menu is on
//! p.33. The CF3D owner’s manual (no tuner) has no RS-232C section.
//! `ke` 00 turns mute on, so the record is `AudioEnabled` (p.45).
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG CF3DAT LCOS projector owner’s manual"
    };
}
framing!(9600, true, "", "");
records! {
    45 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    45 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04|0x06|0x09|0x10..=0x1F } "1F";
    45 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    45 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    45 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    45 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    45 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    46 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    46 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    46 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    46 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    46 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    46 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    46 rw ChannelAdd "mb" "FF" { value: 0x00..=0x01 } "01";
    46 rw ColorTemperature "ku" "FF" { value: 0x00..=0x02|0x04 } "04";
    47 rw BlackLevel "nm" "FF" { value: 0x00..=0x01 } "01";
    47 rw EnergySaving "np" "FF" { value: 0x00..=0x01 } "01";
    47 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    47 rw ExternalInput "xb" "FF" { value: 0x00..=0x01|0x10..=0x11|0x20|0x40|0x60|0x90..=0x91 } "91";
    47 wo Key "mc" "FF" { code: 0x00..=0x03|0x06..=0x07|0x09|0x0E..=0x19|0x1A|0x1E|0x28|0x40..=0x41|0x43..=0x45|0x4C..=0x4D|0x5A|0x61|0x63|0x6F|0x71..=0x72|0x79|0x84|0x92|0xA4|0xAA|0xAD|0xBC|0xBF|0xCC|0xCE|0xD5|0xDC|0xEF } "AD";
    47 rw PictureMode "ns" "FF" { value: 0x00..=0x07 } "07";
    48 wo ThreeD "xt" "FF" { mode: 0x00..=0x03, layout: 0x00..=0x03, order: 0x00..=0x01, depth: 0x00..=0x0E } "03 03 01 0E";
    48 wo ThreeDOrder "xv" "FF" { option: 0x00, value: 0x00..=0x01 } "00 01";
    48 wo ThreeDDepth "xv" "FF" { option: 0x01, value: 0x00..=0x0E } "01 0E";
    48 wo ThreeDViewpoint "xv" "FF" { option: 0x02, value: 0x00..=0x0E } "02 0E";
}
