//! [LG LCD/Plasma owner’s manual 42LB7RF/47LY3RF/60PY3RF series](https://gscs-b2c.lge.com/downloadFile?fileId=KROWM000174712.pdf).
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG LCD/Plasma owner’s manual 42LB7RF/47LY3RF/60PY3RF series"
    };
}
framing!(9600, true, "", "");
records! {
    99 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    99 rw Aspect "kc" "FF" { value: 0x01..=0x08 } "08";
    99 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    99 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    99 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    99 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    99 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    99 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    99 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    100 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    100 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    100 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    100 rw Pip "kn" "FF" { value: 0x00..=0x03 } "03";
    100 rw PipPosition "kq" "FF" { value: 0x00..=0x03 } "03";
    100 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    100 rw ColorTemperature "ku" "FF" { value: 0x00..=0x03 } "03";
    100 rw RedMax3C "kv" "FF" { value: 0x00..=0x3C } "3C";
    100 rw RedMax50 "kv" "FF" { value: 0x00..=0x50 } "50";
    100 rw GreenMax3C "kw" "FF" { value: 0x00..=0x3C } "3C";
    100 rw GreenMax50 "kw" "FF" { value: 0x00..=0x50 } "50";
    100 rw BlueMax3C "k$" "FF" { value: 0x00..=0x3C } "3C";
    100 rw BlueMax50 "k$" "FF" { value: 0x00..=0x50 } "50";
    101 ro Abnormal "kz" "FF" { value: 0x00..=0x09 } "09";
    101 rw Ism "jp" "FF" { value: 0x00..=0x03 } "03";
    101 rw LowPower "jq" "FF" { value: 0x00..=0x01 } "01";
    101 rw OrbiterTime "jr" "FF" { value: 0x01..=0xFE } "FE";
    101 rw OrbiterPixels "js" "FF" { value: 0x01..=0x03 } "03";
    101 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    102 wo Key "mc" "FF" { code: 0..=3|6..=11|14..=26|30|32|38|42|64|65|67|68|83|91|96..=101|112..=114|121|126|176..=181|186|189|224|225 } "08";
    102 rw Input "xb" "FF" { value: 0x20..=0x23|0x40..=0x43|0x60..=0x63|0x90..=0x93 } "23";
    102 rw PipInput "xy" "FF" { value: 0x20..=0x23|0x40..=0x43|0x60..=0x63|0x90..=0x93 } "23";
}

/// Programme selection (ma). LG 42LB7RF/60PY3RF owner’s manual p.101.
/// The acknowledgement contains only the programme number.
pub fn programme(number: u8, sub: bool, two_hundred_presets: bool) -> Result<Request<u8>> {
    if number > if two_hundred_presets { 199 } else { 99 } {
        return Err(Error::InvalidField("programme"));
    }
    Ok(Request::new(
        "ma",
        pack(&[number, 0, sub.into()], " "),
        byte,
        false,
        MAX_ID,
    ))
}
