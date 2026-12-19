//! LG LK45/PZ25/PW45 family owner’s manual pp.109–116.
pub use super::lw::{
    AudioEnabled, AutoConfigure, Backlight, Balance, Bass, Brightness, ChannelAdd, Color,
    ColorTemperature, Contrast, EnergySaving, Ism, Osd, Power, RemoteLock, ScreenMute, Sharpness,
    ThreeD, ThreeDBalance, ThreeDDepth, ThreeDOptimization, ThreeDOrder, ThreeDSize,
    ThreeDViewpoint, Tint, Treble, Volume,
};
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG LK45/PZ25/PW45 family owner’s manual"
    };
}
framing!(9600, false, "", "");
records! {
    113 rw Aspect "kc" "FF" {value:1|2|4|6|7|9|11|0x10..=0x1F} "04";
    115 wo Key "mc" "FF" {code:0..=3|6..=9|0xB|0x10..=0x1A|0x1E|0x20|0x21|0x28|0x30|0x39|0x40|0x41|0x43..=0x45|0x53|0x5B|0x61|0x63|0x71|0x72|0x79|0x7E|0x8E|0x8F|0x91|0x95|0xAA|0xAB|0xB0|0xB1|0xBA|0xDC|0xF0} "08";
    115 wo AnalogTune "ma" "FF" {high:0,low:0..=99,source:0} "00 2F 00";
    115 wo DigitalTune "ma" "FF" {high:0..=3,low:0..=255,source:0x10|0x20} "01 8A 10" where |v:&DigitalTune| u16::from_be_bytes([v.high,v.low])<=999;
    115 wo NordicIrishTune "ma" "FF" {high:0..=39,low:0..=255,source:0x10|0x20} "27 0F 10" where |v:&NordicIrishTune| u16::from_be_bytes([v.high,v.low])<=9999;
    116 rw Input "xb" "FF" {value:0..=3|0x10..=0x13|0x20..=0x23|0x40..=0x43|0x60..=0x63|0x70..=0x73|0x80..=0x83|0x90..=0x93|0xA0..=0xA3} "73";
}
