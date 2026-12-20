//! [LG US770H Commercial Mode Setup Guide 206-4356](https://www.lg.com/us/business/download/resources/CT00001837/206-4356_US770H_Comm_Mode_Setup_Rev_D%5B20210319_023145%5D.pdf), TLT communication parameters.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG US770H Commercial Mode Setup Guide 206-4356"
    };
}
framing!(9600, false, "", "");
records! {
    115 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    115 rw Aspect "kc" "FF" { value: 0x01|0x02|4|6|9|0x0C|0x10..=0x1F } "01";
    115 rw ScreenMute "kd" "FF" { value: 0x00..=0x01|0x10 } "01";
    115 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    115 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    115 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    116 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    116 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    116 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    116 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    116 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    116 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    116 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    116 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    116 wo Equalizer "jv" "FF" { value: 0x00..=0x14|0x20..=0x34|0x40..=0x54|0x60..=0x74|0x80..=0x94 } "14";
    117 rw ChannelAdd "mb" "FF" { value: 0x00..=0x01 } "01";
    118 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    117 wo Tune "ma" "FF" {physical:0..=135,major_high:0..=39,major_low:0..=255,minor_high:0..=3,minor_low:0..=255,source:0..=6|0x22..=0x26|0x43..=0x46|0x63..=0x66} "00 00 1E 00 03 22" where |v:&Tune| {
    let physical=match v.source {
    0|2=>(2..=69).contains(&v.physical),
    1=>(1..=125).contains(&v.physical),
    3..=6|0x43..=0x46=>(1..=135).contains(&v.physical),
    _=>v.physical==0};
    physical && (v.source<2 || ((1..=9999).contains(&u16::from_be_bytes([v.major_high,v.major_low])) && u16::from_be_bytes([v.minor_high,v.minor_low])<=999))
    };
    118 rw Input "xb" "FF" {value:0..=2|0x10|0x11|0x20|0x21|0x40|0x41|0x60|0x90..=0x93} "02";
    119 wo Key "mc" "FF" {code:0x10..=0x19|0x00|0xC0|0x01|0xC1|0x02|0xC2|0x03|0xC3|0x06|0x8E|0x07|0x8F|0x08|0xC4|0x09|0xC5|0xB0|0x28|0xB1|0x39|0xBA|0x40|0xAA|0x41|0xAB|0x43|0x7C|0x44|0x7E|0x0A|0xDC|0x0B|0x60|0x0C|0x61|0x0E|0x63|0x1A|0x71|0x4C|0x72|0x5B|0x79|0x91} "0C";
}
