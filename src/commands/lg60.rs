//! [LG LCD/Plasma TV owner’s manual SAC30708020 (0803-REV04), 32–52LG30/50/60/70, 42/50PG25, 50/60PG60](https://lg.com/us/tv-audio-video/pdf/LG60_manual.pdf).
//! External Control through RS-232C, printed pp.129–135. The section title
//! excludes 32/37/42/47/52LG60. The TV echoes each command (p.129) and sends
//! the Set ID and data in lowercase hexadecimal (p.131). It does not answer
//! in standby.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG LCD/Plasma TV owner’s manual SAC30708020 (0803-REV04)"
    };
}
framing!(9600, true, "", "", echo = true);
records! {
    132 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    132 rw Input "xb" "FF" { value: 0x00..=0x01|0x10..=0x11|0x20..=0x21|0x40..=0x41|0x60|0x90..=0x93 } "93";
    132 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04..=0x06|0x09 } "09";
    132 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    132 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    132 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    132 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    132 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    133 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    133 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    133 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    133 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    133 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    133 rw Treble "kr" "FF" { value: 0x00..=0x64 } "64";
    133 rw Bass "ks" "FF" { value: 0x00..=0x64 } "64";
    133 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    133 rw ColorTemperature "ku" "FF" { value: 0x00..=0x02 } "02";
    134 rw Ism "jp" "FF" { value: 0x01|0x02|0x04|0x08 } "08";
    134 rw PowerSaving "jq" "FF" { value: 0x00..=0x01 } "01";
    134 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    135 rw ChannelAdd "mb" "FF" { value: 0x00..=0x01 } "01";
    135 wo Key "mc" "FF" { code: 0x00..=0x03|0x06..=0x09|0x0B|0x10..=0x1A|0x1E|0x30|0x40..=0x41|0x43..=0x45|0x4C|0x5A..=0x5B|0x76..=0x77|0x7E|0x8E..=0x8F|0xAF|0xB0..=0xB1|0xBA|0xBD|0xBF|0xC4..=0xC5|0xCC|0xCE|0xD0|0xD4..=0xD6|0xDA|0xE9 } "08";
    135 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
}
include!("us_tune.rs");
