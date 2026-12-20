//! [LG MW-71PY10/MW-71PY10G plasma monitor owner’s manual](https://archive.org/download/manualzilla-id-7013847/7013847.pdf).
//! Command 05 maps 0 to mute on (volume off), so `AudioEnabled` 1 means sound on.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG MW-71PY10/MW-71PY10G plasma monitor owner’s manual"
    };
}
framing!(9600, true, "", "");
records! {
    33 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    33 rw Input "kb" "FF" { value: 0x01..=0x09 } "09";
    33 rw Aspect "kc" "FF" { value: 0x00..=0x03 } "03";
    33 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    33 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    33 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    34 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    34 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    34 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    34 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    34 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    34 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    34 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    35 rw Pip "kn" "FF" { value: 0x00..=0x03 } "03";
    35 rw SplitZoom "kp" "FF" { value: 0x00|0x21..=0x24|0x41..=0x45|0x91..=0x99 } "99";
    35 rw PipPosition "kq" "FF" { value: 0x00..=0x03 } "03";
    35 rw Treble "kr" "FF" { value: 0x00..=0x64 } "64";
    35 rw Bass "ks" "FF" { value: 0x00..=0x64 } "64";
    35 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    35 rw ColorTemperature "ku" "FF" { value: 0x00..=0x02 } "02";
    36 rw PipInput "ky" "FF" { value: 0x01..=0x09 } "09";
    36 ro Abnormal "kz" "FF" { value: 0x00..=0x0A } "0A";
    36 rw Ism "jp" "FF" { value: 0x00..=0x03 } "03";
    36 rw LowPower "jq" "FF" { value: 0x00..=0x01 } "01";
    36 rw PictureSize "jt" "FF" { value: 0x00..=0x30 } "30";
    36 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    36 wo Key "mc" "FF" { code: 0x00..=0x03|0x06..=0x09|0x0B|0x0E|0x10..=0x19|0x3E|0x40..=0x41|0x43..=0x44|0x4D|0x52|0x5A..=0x5B|0x60..=0x62|0x64|0x6B|0x75|0x79|0x7B|0x92|0x99|0xBF|0xC6|0xCD..=0xCE|0xD0|0xD4..=0xD5 } "08";
}
