//! LG LN5700/LN5710/LN5750/LN5790 MFL67690903 (2013), External Control
//! Device Setup pp.5–11. Power reads require an already powered display.
pub use super::tv::{
    Aspect, AudioEnabled, Backlight, Balance, Brightness, ChannelAdd, Color, ColorTemperature,
    Contrast, EnergySaving, Ism, Osd, RemoteLock, ScreenMute, Sharpness, ThreeD, ThreeDColor,
    ThreeDDepth, ThreeDNormal, ThreeDOrder, ThreeDSound, ThreeDViewpoint, Tint, Tune,
    TuneMajorMinor, Volume,
};
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG LN5700 series MFL67690903, External Control Device Setup"
    };
}
framing!(9600, false, "", "");
records! {
    7 wo PowerOff "ka" "FF" {value:0} "00";
    7 ro PowerOnStatus "ka" "FF" {value:1} "01";
    10 wo Key "mc" "FF" {code:0..=3|6..=9|0xB|0xE..=0x1A|0x1E|0x20|0x21|0x28|0x30|0x39|0x40..=0x45|0x4C|0x53|0x5B|0x61|0x63|0x71|0x72|0x79|0x7A|0x7C|0x7E|0x8E|0x8F|0x91|0x9F|0xAA|0xAB|0xB0|0xB1|0xBA|0xBD|0xDC} "08";
    10 rw Input "xb" "FF" {value:0..=4|0x10|0x11|0x20|0x21|0x40|0x41|0x90..=0x93} "90";
    11 wo ThreeDGenre "xv" "FF" {option:9,value:0..=4} "09 04";
}
