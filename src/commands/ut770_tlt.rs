//! [LG UT770H Commercial Mode Setup Guide 206-4346](https://www.fullcompass.com/common/files/61736-55UT770HSetupGuide.pdf),
//! TLT pp.109–116. The command and tuning tables match LT TLT. The installer remote
//! additionally lists SAP and discrete power on/off, matching US770H.
pub use super::lt_tlt::{
    Aspect, AudioEnabled, BAUD, Backlight, Balance, Brightness, ChannelAdd, Color,
    ColorTemperature, Contrast, Equalizer, Input, Osd, Power, RemoteLock, ScreenMute, Sharpness,
    Tint, Tune, Volume,
};
pub use super::us770::Key;
#[test]
fn discrete_power() {
    // 206-4346 p.116, discrete power on.
    let r = Key { code: 0xc4 }.write().unwrap();
    assert_eq!(r.encode(1).unwrap(), b"mc 01 C4\r");
    assert_eq!(r.decode(1, b"c 01 OKC4x").unwrap().code, 0xc4);
    assert!(super::lt_tlt::Key { code: 0xc4 }.write().is_err());
}
