//! [LG UR770H Commercial Mode Setup Guide 206-4376](https://www.lg.com/us/business/download/resources/CT00001837/206-4376_UR770H_Comm_Mode_Setup_Rev_A%5B20210825_033706%5D.pdf).
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG UR770H Commercial Mode Setup Guide 206-4376"
    };
}
framing!(9600, false, "", "");
records! {
    113 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    113 rw Aspect "kc" "FF" { value: 0x01|0x02|4|6|9|0x0C|0x10..=0x1F } "01";
    113 rw ScreenMute "kd" "FF" { value: 0x00..=0x01|0x10 } "01";
    114 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    114 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    114 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    114 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    114 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    114 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    114 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    114 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    114 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    115 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    115 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    115 wo Equalizer "jv" "FF" { value: 0x00..=0x14|0x20..=0x34|0x40..=0x54|0x60..=0x74|0x80..=0x94 } "14";
    116 rw ChannelAdd "mb" "FF" { value: 0x00..=0x01 } "01";
    116 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    115 wo Tune "ma" "FF" {physical:0..=135,major_high:0..=39,major_low:0..=255,minor_high:0..=3,minor_low:0..=255,source:0..=6|0x22..=0x26|0x43..=0x46|0x63..=0x66} "00 00 1E 00 03 22" where |v:&Tune| {
    let physical=match v.source {
    0|2=>(2..=69).contains(&v.physical),
    1=>(1..=125).contains(&v.physical),
    3..=6|0x43..=0x46=>(1..=135).contains(&v.physical),
    _=>v.physical==0};
    physical && (v.source<2 || ((1..=9999).contains(&u16::from_be_bytes([v.major_high,v.major_low])) && u16::from_be_bytes([v.minor_high,v.minor_low])<=999))
    };
    116 rw Input "xb" "FF" {value:0..=2|0x10|0x11|0x20|0x21|0x40|0x41|0x60|0x90..=0x93} "02";
    118 wo Key "mc" "FF" {code:0x10..=0x19|0x00|0x01|0x02|0x03|0x06|0x07|0x08|0x09|0x0A|0x0B|0x0C|0x0E|0x1A|0x28|0x39|0x40|0x41|0x43|0x44|0x4C|0x5B|0x60|0x61|0x63|0x71|0x72|0x79|0x7C|0x7E|0x8E|0x8F|0x91|0xAA|0xAB|0xB0|0xB1|0xBA|0xC0|0xC1|0xC2|0xC3|0xC4|0xC5|0xDC} "0C";
    116 wo BlockAtsc "md" "FF" { physical: 0x00..=0xFF, major_high: 0x00..=0x27, major_low: 0x00..=0xFF, minor_high: 0x00..=0x27, minor_low: 0x00..=0xFF, source: 0x02|0x06|0x0B, block: 0x00..=0x01 } "12 00 12 00 02 06 01" where |v:&BlockAtsc| u16::from_be_bytes([v.major_high,v.major_low])<=9999 && u16::from_be_bytes([v.minor_high,v.minor_low])<=999 && match v.source {2=>(2..=69).contains(&v.physical),_=>(1..=135).contains(&v.physical)};
}
