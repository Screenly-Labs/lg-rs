//! [LG plasma monitor owner’s manual U514A, 42PM1M/42PM3MV/50PM1M](https://archive.org/download/manualsonline-id-c62de028-3e27-41dd-9e30-ad8018517b9e/c62de028-3e27-41dd-9e30-ad8018517b9e.pdf).
//! Command 05 maps 1 to mute on, so this profile names it `AudioMute`.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG plasma monitor owner’s manual U514A, 42PM1M/42PM3MV/50PM1M"
    };
}
framing!(9600, true, "", "");
records! {
    35 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    35 rw Input "kb" "FF" { value: 0x00..=0x02|0x04..=0x05 } "05";
    35 rw Aspect "kc" "FF" { value: 0x01..=0x04 } "04";
    35 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    35 rw AudioMute "ke" "FF" { value: 0x00..=0x01 } "01";
    35 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    36 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    36 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    36 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    36 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    36 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    36 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    36 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    36 rw SplitZoom "kp" "FF" { value: 0x00|0x21..=0x24|0x41..=0x45|0x91..=0x99 } "99";
    37 rw Treble "kr" "FF" { value: 0x00..=0x64 } "64";
    37 rw Bass "ks" "FF" { value: 0x00..=0x64 } "64";
    37 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    37 rw ColorTemperature "ku" "FF" { value: 0x00..=0x03 } "03";
    37 rw Red "kv" "FF" { value: 0x00..=0x50 } "50";
    37 rw Green "kw" "FF" { value: 0x00..=0x50 } "50";
    37 rw Blue "k$" "FF" { value: 0x00..=0x50 } "50";
    38 ro Abnormal "kz" "FF" { value: 0x00..=0x0A } "0A";
    38 rw Ism "jp" "FF" { value: 0x00..=0x03 } "03";
    38 rw LowPower "jq" "FF" { value: 0x00..=0x01 } "01";
    38 rw OrbiterTime "jr" "FF" { value: 0x01..=0xFE } "FE";
    38 rw OrbiterPixels "js" "FF" { value: 0x01..=0x03 } "03";
    38 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    38 wo Key "mc" "FF" { code: 0x00..=0x03|0x08..=0x09|0x0B|0x0E|0x10..=0x19|0x43..=0x44|0x4D|0x52|0x5A..=0x5D|0x76..=0x77|0x79|0x98..=0x99|0xAF|0xBF|0xC4..=0xC6|0xD4..=0xD5 } "08";
}
