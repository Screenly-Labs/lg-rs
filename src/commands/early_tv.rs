//! [LG Plasma Monitor MT-42PZ40/41 owner’s manual](https://gscs-b2c.lge.com/open/downloadFile?fileId=KROWM000030497.pdf).
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG Plasma Monitor MT-42PZ40/41 owner’s manual"
    };
}
framing!(115200, true, "", "");
records! {
    24 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    25 rw Aspect "kc" "FF" { value: 0x00..=0x02 } "02";
    25 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    25 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    25 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    25 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    25 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    25 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    25 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    25 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    25 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    25 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    26 rw Treble "kr" "FF" { value: 0x00..=0x64 } "64";
    26 rw Bass "ks" "FF" { value: 0x00..=0x64 } "64";
    26 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    24 rw Input "kb" "FF" { value: 0x00..=0x04 } "04";
    26 rw Pip "kn" "FF" { value: 0x00..=0x04 } "04";
    26 rw PipPosition "kq" "FF" { value: 0x00..=0x03 } "03";
    27 rw ColorTemperature "ku" "FF" { value: 0x00..=0x03 } "03";
    27 rw Red "kv" "FF" { value: 0x00..=0x64 } "64";
    27 rw Green "kw" "FF" { value: 0x00..=0x64 } "64";
    27 rw Blue "k$" "FF" { value: 0x00..=0x64 } "64";
    27 rw PipInput "ky" "FF" { value: 0x00..=0x03 } "03";
    26 rw PipSound "kp" "FF" { value: 0x00..=0x01 } "01";
    27 ro Abnormal "kz" "FF" { value: 0x00..=0x06 } "06";
    27 rw Orbiter "jp" "FF" { value: 0x00..=0x01 } "01";
    27 rw WhiteWash "jq" "FF" { value: 0x00..=0x01 } "01";
}
