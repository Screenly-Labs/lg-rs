//! [LG Digital Signage webOS 6.0 User Guide, 113 commands](https://cdn.cs.1worldsync.com/16/28/16286124-e93f-4603-b62f-894973d634d6.pdf).
//! Overrides for the earlier input tables. Use the shared six definitions through
//! command 113 with IDs up to FF (p.91). Commands 114–129 are absent here.
use super::*;
const MAX_ID: u16 = 255;
macro_rules! source {
    () => {
        "LG Digital Signage webOS 6.0 User Guide (113 commands)"
    };
}
framing!(9600, false, "", "");
records! {
 92 rw Input "xb" "FF" {value:0x20|0x40|0x60|0x70|0x80|0x90..=0x92|0x95..=0x99|0xA0..=0xA2|0xA5..=0xA9|0xC0..=0xC3|0xD0..=0xD3|0xE0..=0xE3} "E3";
 104 wo MultiScreen "xc" "FF" {layout:0x10|0x22..=0x25,main:0x80|0x90..=0x92|0x95..=0x99|0xC0..=0xC3,sub1:0x80|0x90..=0x92|0x95..=0x99|0xC0..=0xC3,sub2:0x80|0x90..=0x92|0x95..=0x99|0xC0..=0xC3,sub3:0x80|0x90..=0x92|0x95..=0x99|0xC0..=0xC3} "24 90 91 92 C0";
 113 wo InputManager "sn B1" "FF" {port:0x90..=0x92|0x95..=0x99|0xC0..=0xC3,pc:0..=1} "92 01";
}
#[test]
fn inputs() {
    // 6.0 p.92, WP600 p.95, 110UM5K-B pp.97,109,118,122.
    assert!(Input::read().encode(256).is_err());
    assert!(Input::read().decode(1, b"b 01 OKF0x").is_err());
    assert!(wp600::Input::read().decode(1, b"b 01 OKF0x").is_ok());
    assert!(wp600::Input::read().decode(1, b"b 01 OKC5x").is_err());
    assert!(six::Input::read().decode(1, b"b 01 OKC5x").is_ok());
    assert!(six::Input::read().decode(1, b"b 01 OKE8x").is_err());
    assert!(six::BaseInputManager { port: 0x93, pc: 1 }.write().is_err());
    assert!(six::InputManager { port: 0x93, pc: 1 }.write().is_ok());
    assert!(
        six::MultiScreen::pip(0xf1, 0x90, 0x91, 0x92)
            .write()
            .is_ok()
    );
}
