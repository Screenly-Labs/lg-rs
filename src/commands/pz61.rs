//! [LG plasma TV owner’s manual, RU-42PZ61/71, RU-50PZ61 and RU-60PZ61](https://archive.org/download/manualsonline-id-81732a33-b912-4fab-8915-3990f7a5f373/81732a33-b912-4fab-8915-3990f7a5f373.pdf).
//! Command 05 maps 0 to mute on (volume off), so `AudioEnabled` 1 means sound on.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG plasma TV owner’s manual, RU-42PZ61/71, RU-50PZ61 and RU-60PZ61"
    };
}
framing!(9600, true, "", "");
records! {
    38 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    38 rw Input "kb" "FF" { value: 0x00..=0x06 } "06";
    38 rw Aspect "kc" "FF" { value: 0x00..=0x03 } "03";
    38 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    38 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    38 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    38 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    38 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    39 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    39 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    39 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    39 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    39 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    39 rw Pip "kn" "FF" { value: 0x00..=0x03 } "03";
    39 rw SplitZoom "kp" "FF" { value: 0x00|0x21..=0x24|0x41..=0x45|0x91..=0x99 } "99";
    39 rw PipPosition "kq" "FF" { value: 0x00..=0x03 } "03";
    39 rw Treble "kr" "FF" { value: 0x00..=0x64 } "64";
    40 rw Bass "ks" "FF" { value: 0x00..=0x64 } "64";
    40 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    40 rw ColorTemperature "ku" "FF" { value: 0x00..=0x03 } "03";
    40 rw Red "kv" "FF" { value: 0x00..=0x3C } "3C";
    40 rw Green "kw" "FF" { value: 0x00..=0x3C } "3C";
    40 rw Blue "k$" "FF" { value: 0x00..=0x3C } "3C";
    40 rw PipInput "ky" "FF" { value: 0x00..=0x06 } "06";
    40 ro Abnormal "kz" "FF" { value: 0x00..=0x0A } "0A";
    41 rw Ism "jp" "FF" { value: 0x00..=0x03 } "03";
    41 rw LowPower "jq" "FF" { value: 0x00..=0x01 } "01";
    41 rw OrbiterTime "jr" "FF" { value: 0x01..=0xFE } "FE";
    41 rw OrbiterPixels "js" "FF" { value: 0x01..=0x09 } "09";
    41 rw PictureSize "jt" "FF" { value: 0x00..=0x20 } "20";
    41 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    41 wo Channel "ma" "FF" { physical: 0x01..=0x7D, reserved1: 0x00, reserved2: 0x00, attribute: 0x00..=0x01|0x10..=0x11 } "7D 00 00 11" where |v: &Channel| if v.attribute & 1 == 0 { matches!(v.physical, 0x02..=0x45) } else { matches!(v.physical, 0x01|0x0E..=0x7D) };
    41 rw ChannelAdd "mb" "FF" { value: 0x00..=0x01 } "01";
    41 wo Key "mc" "FF" { code: 0x00..=0x03|0x08..=0x0B|0x0E|0x10..=0x19|0x1A|0x1E|0x39|0x43..=0x44|0x4D|0x52|0x54..=0x55|0x5A|0x60..=0x64|0x71..=0x72|0x76..=0x77|0x79|0x7B|0x98..=0x99|0xAF|0xBF|0xC4..=0xC6|0xD0|0xD4..=0xD6 } "08";
}
