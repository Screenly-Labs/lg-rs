//! LG Digital Signage webOS 3.2, 97-command revision pp.55–80.
//! Includes Play via URL, frame control and multichannel.
pub use super::signage::*;
use super::*;
const MAX_ID: u16 = 255;
macro_rules! source {
    () => {
        "LG Digital Signage webOS 3.2 User Guide (97-command revision)"
    };
}
framing!(9600, false, "", "");
records! {
    60 rw Input "xb" "FF" {value:0x20|0x40|0x60|0x70|0x80|0x90..=0x92|0x95..=0x98|0xA0..=0xA2|0xA5..=0xA8|0xC0|0xD0|0xE0..=0xE3} "E3";
    80 rw FrameControl "sn B7" "FF" {value:0..=1} "01";
    80 wo Multichannel "sn 76" "FF" {value:1..=9} "09";
}
