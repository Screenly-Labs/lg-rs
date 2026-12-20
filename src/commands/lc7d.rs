//! [LG LCD/Plasma TV owner’s manual 32/37/42LC7D, 42/50PC5D (printed pages)](https://web.archive.org/web/20240704002051/https://www.lg.com/us/support/products/documents/eng.pdf).
//! External Control through RS-232C, pp.86–91. The TV echoes each command,
//! then sends CR LF, the acknowledgement and CR LF (p.88). It sends the Set ID
//! and data in lowercase hexadecimal and does not answer in standby.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG LCD/Plasma TV owner’s manual 32/37/42LC7D, 42/50PC5D (printed pages)"
    };
}
framing!(9600, true, "", "", echo = true);
records! {
    89 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    89 rw Input "kb" "FF" { value: 0x00..=0x05|0x07..=0x09 } "09";
    89 rw Aspect "kc" "FF" { value: 0x01..=0x06 } "06";
    89 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    89 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    89 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    89 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    89 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    89 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    90 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    90 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    90 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    90 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    90 rw Treble "kr" "FF" { value: 0x00..=0x64 } "64";
    90 rw Bass "ks" "FF" { value: 0x00..=0x64 } "64";
    90 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    90 rw ColorTemperature "ku" "FF" { value: 0x00..=0x03 } "03";
    90 rw Ism "jp" "FF" { value: 0x01|0x02|0x04|0x08 } "08";
    90 rw LowPower "jq" "FF" { value: 0x00..=0x01 } "01";
    91 rw ChannelAdd "mb" "FF" { value: 0x00..=0x01 } "01";
    91 wo Key "mc" "FF" { code: 0x00..=0x03|0x06..=0x0B|0x0E..=0x1A|0x1E|0x39|0x40..=0x41|0x43..=0x44|0x4C..=0x4D|0x52|0x5A..=0x5B|0x76..=0x77|0x79|0x7E|0xAF|0xBF|0xC4..=0xC5|0xCB..=0xCC|0xCE|0xD0|0xD4..=0xD6|0xE0..=0xE1 } "08";
    91 rw ExternalInput "xb" "FF" { value: 0x00..=0x01|0x10..=0x11|0x20..=0x21|0x40..=0x41|0x60|0x90..=0x91 } "91";
    91 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
}
include!("us_tune.rs");
