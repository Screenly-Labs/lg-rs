//! [LG Plasma Monitor owner’s manual 3828VA0296J, MU-42PZ11/A/B/G/K/S and MU-42PZ15/A/B/G/K/S](https://archive.org/download/manualsbase-id-87481/87481.pdf).
//! External control, pp.47–52; the printed page equals the PDF page. Set IDs
//! 1–99, 0 addresses every set (p.48). Data 00–64H map to steps 0–100 (p.50).
//! The section matches `mu60` except that `z` has no twin picture (p.51).
//! Command 05 maps 0 to mute on (volume off), so `AudioEnabled` 1 means sound
//! on, and command 04 maps 0 to picture off, so the record is `PictureVisible`.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG Plasma Monitor owner’s manual 3828VA0296J, MU-42PZ11/15"
    };
}
framing!(2400, false, "", "");
// The p.48 summary lists `a` 0–1, `z` 0–3 and `e` 0–1; the detail tables on
// p.51 define 0–3, 0–2 and 0–2, which are used. `j` transmits only 1 and
// acknowledges 0 or 1 (p.52).
records! {
    49 rw Power "p" "FF" { value: 0x00..=0x01 } "01";
    49 ro PowerSource "p" "FF" { source: 0x00..=0x04 } "04";
    49 rw Input "i" "FF" { value: 0x00..=0x03 } "03";
    49 rw Aspect "r" "FF" { value: 0x00..=0x02 } "02";
    49 rw PictureVisible "m" "FF" { value: 0x00..=0x01 } "01";
    49 rw AudioEnabled "w" "FF" { value: 0x00..=0x01 } "01";
    50 rw Volume "v" "FF" { value: 0x00..=0x64 } "64";
    50 rw Contrast "k" "FF" { value: 0x00..=0x64 } "64";
    50 rw Brightness "b" "FF" { value: 0x00..=0x64 } "64";
    50 rw Color "c" "FF" { value: 0x00..=0x64 } "64";
    50 rw Tint "t" "FF" { value: 0x00..=0x64 } "64";
    50 rw Sharpness "s" "FF" { value: 0x00..=0x64 } "64";
    51 rw Osd "d" "FF" { value: 0x00..=0x01 } "01";
    51 ro Abnormal "a" "FF" { value: 0x00..=0x03 } "03";
    51 rw Pip "z" "FF" { value: 0x00..=0x02 } "02";
    51 rw PipInput "e" "FF" { value: 0x00..=0x02 } "02";
    52 rw PipSound "u" "FF" { value: 0x00..=0x01 } "01";
    52 rw PipPosition "x" "FF" { value: 0x00..=0x03 } "03";
    52 wo RemoteAdjustment "j" "FF" { value: 0x01 } "01";
    52 ro AdjustmentMode "j" "FF" { value: 0x00..=0x01 } "01";
}
