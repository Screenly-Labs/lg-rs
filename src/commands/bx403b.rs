//! [LG BX403B/BX503 DLP projector owner’s manual (Projector Central PDF)](https://www.projectorcentral.com/pdf/projector_manual_6190.pdf).
//! The cover names BX503 and BX403B. Set ID and RS-232C, PDF pp.32–36
//! (printed pages are the same), with IR key codes on p.36. Set IDs 1–99,
//! communication 9600 bps 8N1 (pp.32, 34). Projector Central serves the same
//! file for its BX503B page (`projector_manual_6191.pdf`). A separate
//! [BX503B/BX403B edition](https://www.projectisle.com.au/Images/Products/27670/lg_bx503b_manual.pdf)
//! prints the same commands and ranges on pp.32–36 but lists 22 key codes,
//! without Timer (26), White Peaking (69) and Gamma (6E).
//! The p.33 summary lists `ku` 0–3; the p.35 detail gives 0, 1, 2 and 4.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG BX403B/BX503 DLP projector owner’s manual"
    };
}
framing!(9600, true, "", "");
records! {
    34 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    34 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x05 } "05";
    34 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    35 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    35 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    35 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    35 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    35 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    35 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    35 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    35 rw ColorTemperature "ku" "FF" { value: 0x00..=0x02|0x04 } "04";
    35 rw RedGain "jw" "FF" { value: 0x00..=0x64 } "64";
    36 rw GreenGain "jy" "FF" { value: 0x00..=0x64 } "64";
    36 rw BlueGain "jz" "FF" { value: 0x00..=0x64 } "64";
    36 rw EnergySaving "np" "FF" { value: 0x00..=0x01 } "01";
    36 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    36 rw ExternalInput "xb" "FF" { value: 0x20|0x60..=0x61|0x90 } "90";
    36 wo Key "mc" "FF" { code: 0x02..=0x03|0x0E|0x26|0x40..=0x41|0x43..=0x44|0x4D..=0x4F|0x5B|0x5C|0x68..=0x69|0x6E|0x79|0x84|0x92|0x96..=0x97|0xA4|0xAD|0xBC|0xEF } "AD";
}
