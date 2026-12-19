//! [LG Plasma Monitor owner’s manual 3828VA0305D, MZ-42PZ13/17 and MT-42PZ15/17](https://gscs-b2c.lge.com/open/downloadFile?fileId=KROWM000031656.pdf).
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG Plasma Monitor owner’s manual 3828VA0305D, MZ-42PZ13/17 and MT-42PZ15/17"
    };
}
framing!(2400, false, "", "");
records! {
    46 rw Power "p" "FF" { value: 0x00..=0x01 } "01";
    46 ro PowerSource "p" "FF" { source: 0x00..=0x04 } "04";
    47 rw Input "i" "FF" { value: 0x00..=0x03 } "03";
    47 rw Aspect "r" "FF" { value: 0x00..=0x02 } "02";
    47 rw PictureVisible "m" "FF" { value: 0x00..=0x01 } "01";
    47 rw AudioEnabled "w" "FF" { value: 0x00..=0x01 } "01";
    47 rw Volume "v" "FF" { value: 0x00..=0x64 } "64";
    47 rw Contrast "k" "FF" { value: 0x00..=0x64 } "64";
    48 rw Brightness "b" "FF" { value: 0x00..=0x64 } "64";
    48 rw Color "c" "FF" { value: 0x00..=0x64 } "64";
    48 rw Tint "t" "FF" { value: 0x00..=0x64 } "64";
    48 rw Sharpness "s" "FF" { value: 0x00..=0x64 } "64";
    48 rw Osd "d" "FF" { value: 0x00..=0x01 } "01";
    48 ro FanAlarm "a" "FF" { value: 0x00..=0x01 } "01";
    49 rw Pip "z" "FF" { value: 0x00..=0x03 } "03";
    49 rw PipInput "e" "FF" { value: 0x00..=0x01 } "01";
    49 rw PipSound "u" "FF" { value: 0x00..=0x01 } "01";
    49 rw PipPosition "x" "FF" { value: 0x00..=0x03 } "03";
    49 rw RemoteAdjustment "j" "FF" { value: 0x00..=0x01 } "01";
}
