//! [LG Plasma TV 42PX3RV/42PX4RV owner’s manual](https://gscs-b2c.lge.com/open/downloadFile?fileId=KROWM000106656.pdf).
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG Plasma TV 42PX3RV/42PX4RV owner’s manual"
    };
}
framing!(9600, true, "", "");
records! {
    37 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    37 rw Aspect "kc" "FF" { value: 0x01..=0x04 } "04";
    37 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    37 rw AudioMute "ke" "FF" { value: 0x00..=0x01 } "01";
    37 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    37 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    37 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    38 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    38 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    38 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    38 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    38 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    38 rw Treble "kr" "FF" { value: 0x00..=0x64 } "64";
    38 rw Bass "ks" "FF" { value: 0x00..=0x64 } "64";
    39 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    37 rw Input "kb" "FF" { value: 0x00..=0x06 } "06";
    38 rw Pip "kn" "FF" { value: 0x00..=0x03|0x05 } "03";
    38 rw PipPosition "kq" "FF" { value: 0x00..=0x03 } "03";
    39 rw ColorTemperature "ku" "FF" { value: 0x00..=0x03 } "03";
    39 rw Red "kv" "FF" { value: 0x00..=0x50 } "50";
    39 rw Green "kw" "FF" { value: 0x00..=0x50 } "50";
    39 rw Blue "k$" "FF" { value: 0x00..=0x50 } "50";
    39 rw PipInput "ky" "FF" { value: 0x00..=0x06 } "06";
    39 ro Abnormal "kz" "FF" { value: 0x00..=0x0A } "0A";
    39 rw Ism "jp" "FF" { value: 0x00..=0x03 } "03";
    40 rw PictureSize "jt" "FF" { value: 0x00..=0x20 } "20";
    40 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    40 wo Channel "ma" "FF" { physical: 0x00..=0x7D, reserved1: 0x00, reserved2: 0x00, reserved3: 0x00, reserved4: 0x00, source: 0x00|0x01|0x80|0x81 } "7D 00 00 00 00 00";
    40 rw LowPower "jq" "FF" { value: 0x00..=0x01 } "01";
    40 rw OrbiterTime "jr" "FF" { value: 0x01..=0xFE } "FE";
    40 rw OrbiterPixels "js" "FF" { value: 0x01..=0x03 } "03";
    40 rw ChannelAdd "mb" "FF" { value: 0x00..=0x01 } "01";
    41 rw ExternalInput "xb" "FF" { value: 0x20..=0x21|0x40..=0x41|0x50..=0x51|0x60..=0x61|0x90..=0x91 } "21";
    41 rw ExternalPipInput "xy" "FF" { value: 0x20..=0x21|0x40..=0x41|0x50..=0x51|0x60..=0x61|0x90..=0x91 } "21";
    41 wo Key "mc" "FF" { code: 0x00..=0x03|0x06..=0x0B|0x0E|0x10..=0x1A|0x1E|0x39|0x40..=0x41|0x43..=0x44|0x4D|0x52|0x54..=0x55|0x5A..=0x5D|0x60..=0x64|0x71..=0x72|0x76|0x79|0x98..=0x99|0xAF|0xBF|0xC4..=0xC6|0xD0|0xD4..=0xD6 } "08";
}
