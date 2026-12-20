//! [LG WP600/WP600-B owner's manual](https://cdn.assetserver.net/_assets/lg/pdf/wp600b-manual.pdf).
//! Use the shared six records for the other commands including set-only SiApp.
use super::*;
const MAX_ID: u16 = 1000;
macro_rules! source {
    () => {
        "LG WP600/WP600-B owner's manual"
    };
}
framing!(9600, false, "", "");
records! {
 95 rw Input "xb" "FF" {value:0x20|0x40|0x60|0x70|0x80|0x90..=0x92|0x95..=0x99|0xA0..=0xA2|0xA5..=0xA9|0xC0..=0xC3|0xD0..=0xD3|0xE0..=0xE3|0xF0|0xF2..=0xF9} "F9";
}
