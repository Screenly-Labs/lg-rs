//! [LG LT570H 206-4340, LT560H 206-4339, UV770H 206-4323 and UU770H 206-4333 (LT570H page numbers)](https://www.lg.com/us/business/download/resources/CT00001837/206-4340_LT570H_Comm_Mode_Setup_Rev_A%5B20190801_064447%5D.pdf).
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG LT570H 206-4340, LT560H 206-4339, UV770H 206-4323 and UU770H 206-4333 (LT570H page numbers)"
    };
}
framing!(9600, false, "", "");
records! {
    78 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    78 rw Aspect "kc" "FF" { value: 0x01|0x02|4|6|9|0x0C|0x10..=0x1F } "01";
    78 rw ScreenMute "kd" "FF" { value: 0x00..=0x01|0x10 } "01";
    78 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    79 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    79 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    79 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    79 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    79 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    79 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    79 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    79 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    79 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    80 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    80 wo Equalizer "jv" "FF" { value: 0x00..=0x14|0x20..=0x34|0x40..=0x54|0x60..=0x74|0x80..=0x94 } "14";
    81 rw ChannelAdd "mb" "FF" { value: 0x00..=0x01 } "01";
    81 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    80 wo Tune "ma" "FF" {physical:0..=135,major_high:0..=39,major_low:0..=255,minor_high:0..=3,minor_low:0..=255,source:0|1|2|6|0x22|0x26|0x46|0x66} "00 00 1E 00 03 22" where |v:&Tune| {
    let physical=match v.source {
    0|2=>(2..=69).contains(&v.physical),
    1=>(1..=125).contains(&v.physical),
    3..=6|0x43..=0x46=>(1..=135).contains(&v.physical),
    _=>v.physical==0};
    physical && (v.source<2 || ((1..=9999).contains(&u16::from_be_bytes([v.major_high,v.major_low])) && u16::from_be_bytes([v.minor_high,v.minor_low])<=999))
    };
    81 rw Input "xb" "FF" {value:0..=2|0x10|0x11|0x20|0x21|0x40|0x41|0x60|0x90..=0x93} "02";
    82 wo Key "mc" "FF" {code:0x10..=0x19|0x00|0x01|0x02|0x03|0x06|0x07|0x08|0x09|0x0B|0x0C|0x0E|0x1A|0x28|0x39|0x40|0x41|0x43|0x44|0x4C|0x5B|0x60|0x61|0x63|0x71|0x72|0x79|0x7C|0x7E|0x8E|0x8F|0x91|0xAA|0xAB|0xB0|0xB1|0xBA|0xC0|0xC1|0xC2|0xC3|0xDC} "0C";
}
