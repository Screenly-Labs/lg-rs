//! [LG RD-JT90 DLP projector owner’s manual (Projector Central PDF)](https://www.projectorcentral.com/pdf/projector_manual_3174.pdf).
//! Set ID and RS-232C, PDF pp.26–30 (printed pages are the same). Set IDs
//! 1–99, communication 115200 bps 8N1 (pp.26, 27). The menu-step mapping is
//! 00–64H for steps 0–100, and tint 00–64H for −50 to +50 (p.28). The
//! section has no `mc` key command. `ke` 01 turns mute on, so the record is
//! `AudioMute`. This manual covers RD-JT90 only; the RD-JT30/31, RD-JT40/41,
//! RD-JT50/52 and RD-JT91/92 manuals give no protocol and are not mapped here.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG RD-JT90 DLP projector owner’s manual"
    };
}
framing!(115200, true, "", "");
// p.28 and p.30: RGB-DTV and DVI-DTV are acknowledged as RGB-PC and DVI-PC,
// so the echo-checked records accept only codes that are returned unchanged.
// `kb` and `xb` writes of the DTV codes use the functions below.
records! {
    28 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    28 rw Input "kb" "FF" { value: 0x02..=0x04|0x07|0x09 } "09";
    28 rw Aspect "kc" "FF" { value: 0x01..=0x02 } "02";
    28 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    28 rw AudioMute "ke" "FF" { value: 0x00..=0x01 } "01";
    28 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    29 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    29 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    29 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    29 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    29 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    29 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    29 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    29 rw ColorTemperature "ku" "FF" { value: 0x00..=0x02 } "02";
    30 rw RedGain "jw" "FF" { value: 0x00..=0x64 } "64";
    30 rw GreenGain "jy" "FF" { value: 0x00..=0x64 } "64";
    30 rw BlueGain "jz" "FF" { value: 0x00..=0x64 } "64";
    30 rw LowPower "jq" "FF" { value: 0x00..=0x01 } "01";
    30 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    30 rw ExternalInput "xb" "FF" { value: 0x20|0x30|0x40|0x60|0x80 } "80";
}

fn dtv<R>(code: &'static str, sent: u8, decode: fn(&str) -> Result<R>) -> Request<R> {
    Request::new(code, format!("{sent:02X}"), decode, false, MAX_ID).profile(
        BAUD,
        UNSUPPORTED,
        omit_address(code),
        fixed_address(code),
    )
}
fn expect<R>(value: Result<R>, field: fn(&R) -> u8, wanted: u8) -> Result<R> {
    value.and_then(|v| {
        if field(&v) == wanted {
            Ok(v)
        } else {
            Err(Error::InvalidReply)
        }
    })
}

/// Select RGB-DTV with `kb 06` (p.28). The projector acknowledges RGB-PC (07).
pub fn input_rgb_dtv() -> Request<Input> {
    dtv("kb", 0x06, |s| expect(Input::parse(s), |v| v.value, 0x07))
}
/// Select DVI-DTV with `kb 08` (p.28). The projector acknowledges DVI-PC (09).
pub fn input_dvi_dtv() -> Request<Input> {
    dtv("kb", 0x08, |s| expect(Input::parse(s), |v| v.value, 0x09))
}
/// Select RGB-DTV with `xb 50` (p.30). The projector acknowledges RGB-PC (60).
pub fn external_input_rgb_dtv() -> Request<ExternalInput> {
    dtv("xb", 0x50, |s| {
        expect(ExternalInput::parse(s), |v| v.value, 0x60)
    })
}
/// Select DVI-DTV with `xb 70` (p.30). The projector acknowledges DVI-PC (80).
pub fn external_input_dvi_dtv() -> Request<ExternalInput> {
    dtv("xb", 0x70, |s| {
        expect(ExternalInput::parse(s), |v| v.value, 0x80)
    })
}
