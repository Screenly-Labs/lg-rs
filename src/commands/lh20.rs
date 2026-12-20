//! [LG LCD TV owner’s manual SAC33601901 (0901-REV01), 19–42LH20, 32–47LH30, 19–26LU55](https://images10.newegg.com/User-Manual/User_Manual_89-005-079.pdf).
//! External Control through RS-232C, pp.110–115. The TV echoes each command
//! (p.110) and sends the Set ID and data in lowercase hexadecimal (p.112). It
//! does not answer in standby.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG LCD TV owner’s manual SAC33601901 (0901-REV01)"
    };
}
framing!(9600, true, "", "", echo = true);
records! {
    113 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    113 rw Input "xb" "FF" { value: 0x00..=0x01|0x10..=0x11|0x20..=0x21|0x40..=0x41|0x60|0x90..=0x92 } "92";
    113 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04|0x06|0x09|0x10..=0x1F } "1F";
    113 rw ScreenMute "kd" "FF" { value: 0x00..=0x01|0x10 } "10";
    113 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    113 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    113 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    113 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    113 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    113 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    114 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    114 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    114 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    114 rw Treble "kr" "FF" { value: 0x00..=0x64 } "64";
    114 rw Bass "ks" "FF" { value: 0x00..=0x64 } "64";
    114 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    114 rw ColorTemperature "ku" "FF" { value: 0x00..=0x02 } "02";
    114 rw EnergySaving "jq" "FF" { value: 0x00..=0x03|0x05 } "05";
    114 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    115 rw ChannelAdd "mb" "FF" { value: 0x00..=0x01 } "01";
    115 wo Key "mc" "FF" { code: 0x00..=0x03|0x06..=0x09|0x0B|0x10..=0x1A|0x1E|0x28|0x30|0x40..=0x41|0x43..=0x45|0x4C|0x5A|0x61|0x63|0x71..=0x72|0x76..=0x77|0x7E|0x8E..=0x8F|0x95|0xAA|0xAF|0xBF|0xC4..=0xC5|0xCC|0xCE|0xD0|0xD5..=0xD6|0xE9 } "08";
    115 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
}
include!("us_tune.rs");
