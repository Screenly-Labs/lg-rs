//! [LG LCD/Plasma TV owner’s manual 38289U0527B (0603-REV03), 32/37/42LC2D, 42PC3D, 42PC1DVH, 50PC3D](https://web.archive.org/web/20211018073631/https://www.lg.com/us/support/products/documents/37LC2D.pdf).
//! External Control Device Setup, pp.54–61. Unlike the 2007–2009 manuals,
//! this one documents no command echo. Volume mute data 01 mutes the sound.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG LCD/Plasma TV owner’s manual 38289U0527B (0603-REV03)"
    };
}
framing!(9600, true, "", "");
records! {
    56 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    56 rw Input "kb" "FF" { value: 0x00..=0x08 } "08";
    56 rw Aspect "kc" "FF" { value: 0x01..=0x06|0x10..=0x1F } "1F";
    56 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    56 rw AudioMute "ke" "FF" { value: 0x00..=0x01 } "01";
    56 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    56 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    56 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    57 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    57 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    57 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    57 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    57 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    57 rw Treble "kr" "FF" { value: 0x00..=0x64 } "64";
    57 rw Bass "ks" "FF" { value: 0x00..=0x64 } "64";
    57 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    57 rw ColorTemperature "ku" "FF" { value: 0x00..=0x02 } "02";
    58 rw Ism "jp" "FF" { value: 0x01|0x02|0x04|0x08 } "08";
    58 rw LowPower "jq" "FF" { value: 0x00..=0x01 } "01";
    58 rw OrbiterTime "jr" "FF" { value: 0x01..=0xFE } "FE";
    58 rw OrbiterPixels "js" "FF" { value: 0x01..=0x03 } "03";
    59 rw ChannelAdd "mb" "FF" { value: 0x00..=0x01 } "01";
    59 wo Key "mc" "FF" { code: 0x00..=0x03|0x06..=0x0B|0x0E..=0x1A|0x1E|0x39|0x40..=0x41|0x43..=0x44|0x4C..=0x4D|0x52|0x5A..=0x5B|0x65|0x76..=0x77|0x79|0xA9..=0xAA|0xAF|0xBF|0xC4..=0xC6|0xCB|0xD0|0xD4..=0xD7 } "08";
    59 rw ExternalInput "xb" "FF" { value: 0x00..=0x01|0x10..=0x11|0x20..=0x21|0x40..=0x41|0x50|0x60|0x90 } "90";
}
include!("us_tune.rs");
