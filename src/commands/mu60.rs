//! [LG Plasma Monitor owner’s manual 3828VA0277Q, MU-60PZ12/A/B/K/S and MU-60PZ15/A/B/K/S](https://archive.org/download/manualzilla-id-7251734/7251734.pdf).
//! External control, pp.50–55; the printed page equals the PDF page. Set IDs
//! 1–99, 0 addresses every set (p.51). Data 00–64H map to steps 0–100 (p.53).
//! Command 05 maps 0 to mute on (volume off), so `AudioEnabled` 1 means sound
//! on, and command 04 maps 0 to picture off, so the record is `PictureVisible`.
//! The MT-60PZ12/MT-60PZ14/MZ-60PZ14 manuals [3828VA0330A](https://archive.org/download/manualzilla-id-7251753/7251753.pdf)
//! and [3828VA0373E](https://archive.org/download/manualzilla-id-7274559/7274559.pdf) (V models)
//! print the same commands, ranges and page numbers (pp.51–55); they differ
//! only in spelling and in resolution notes.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG Plasma Monitor owner’s manual 3828VA0277Q, MU-60PZ12/15"
    };
}
framing!(2400, false, "", "");
// The p.51 summary lists `a` 0–1 and `e` 0–1; the detail tables on p.54
// define 0–3 and 0–2, which are used. `j` transmits only 1 and acknowledges
// 0 or 1 (p.55).
records! {
    52 rw Power "p" "FF" { value: 0x00..=0x01 } "01";
    52 ro PowerSource "p" "FF" { source: 0x00..=0x04 } "04";
    52 rw Input "i" "FF" { value: 0x00..=0x03 } "03";
    52 rw Aspect "r" "FF" { value: 0x00..=0x02 } "02";
    52 rw PictureVisible "m" "FF" { value: 0x00..=0x01 } "01";
    52 rw AudioEnabled "w" "FF" { value: 0x00..=0x01 } "01";
    53 rw Volume "v" "FF" { value: 0x00..=0x64 } "64";
    53 rw Contrast "k" "FF" { value: 0x00..=0x64 } "64";
    53 rw Brightness "b" "FF" { value: 0x00..=0x64 } "64";
    53 rw Color "c" "FF" { value: 0x00..=0x64 } "64";
    53 rw Tint "t" "FF" { value: 0x00..=0x64 } "64";
    53 rw Sharpness "s" "FF" { value: 0x00..=0x64 } "64";
    54 rw Osd "d" "FF" { value: 0x00..=0x01 } "01";
    54 ro Abnormal "a" "FF" { value: 0x00..=0x03 } "03";
    54 rw Pip "z" "FF" { value: 0x00..=0x03 } "03";
    54 rw PipInput "e" "FF" { value: 0x00..=0x02 } "02";
    55 rw PipSound "u" "FF" { value: 0x00..=0x01 } "01";
    55 rw PipPosition "x" "FF" { value: 0x00..=0x03 } "03";
    55 wo RemoteAdjustment "j" "FF" { value: 0x01 } "01";
    55 ro AdjustmentMode "j" "FF" { value: 0x00..=0x01 } "01";
}
