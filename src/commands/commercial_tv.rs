//! LED TV MFL71697902 (2022 revision), External Control Device Setup pp.26–33.
//! The 2023 UM7/UM6 MFL72005101 installation manual pp.67–73 also lists sn A8.
pub use super::oled::{
    Aspect, AudioEnabled, AutoConfigure, Backlight, Balance, BlockAtsc, BlockDvb, Brightness,
    ChannelAdd, Color, ColorTemperature, Contrast, EnergySaving, Equalizer, FailOver, Input, Osd,
    Power, RemoteLock, ScreenMute, Sharpness, Tint, Tune, Volume, priorities,
};
use super::*;
const MAX_ID: u16 = 1000;
macro_rules! source {
    () => {
        "LG LED TV MFL71697902, External Control Device Setup"
    };
}
framing!(9600, false, "", "");
records! {
    33 wo Play "sn A8" "FF" { value:1 } "01";
    31 wo Key "mc" "FF" { code: 0..=3|6..=9|0x0B|0x0C|0x10..=0x1A|0x20|0x21|0x28|0x39|0x40|0x41|0x43|0x44|0x53|0x5B|0x61|0x63|0x71|0x72|0x7C|0x8E|0x8F|0x91|0x95|0x9F|0xAA|0xAB|0xAF|0xB0|0xB1|0xB5|0xBA|0xDC|0xE8|0xF0 } "08";
}
