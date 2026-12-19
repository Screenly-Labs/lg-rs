//! [LG Monitor Signage 84WS70MS owner’s manual](https://gscs-b2c.lge.com/downloadFile?fileId=KROWM000473659.pdf).
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG Monitor Signage 84WS70MS owner’s manual"
    };
}
framing!(9600, false, "", "");
records! {
    55 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    55 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    55 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    55 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    55 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    55 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    55 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    55 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    55 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    55 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    55 rw FailOver "mi" "FF" { value: 0x00..=0x02 } "02";
    55 rw AutomaticStandby "mn" "FF" { value: 0x00..=0x01 } "01";
    55 rw RedGain "jm" "FF" { value: 0x00..=0xFE } "FE";
    55 rw GreenGain "jn" "FF" { value: 0x00..=0xFE } "FE";
    55 rw BlueGain "jo" "FF" { value: 0x00..=0xFE } "FE";
    55 ro Temperature "dn" "FF" { value: 0x00..=0xFF } "FF";
    61 wo Key "mc" "FF" { code: 0x02..=0x03|0x06..=0x09|0x0B|0x10..=0x19|0x28|0x40..=0x41|0x43..=0x44|0x4D|0x5B|0x61|0x63|0x71..=0x72|0x76..=0x77|0x79|0x7B|0x8E..=0x8F|0x95|0x99|0xAF|0xB0..=0xB1|0xBA|0xC4..=0xC5|0xE0..=0xE1|0x5A|0xD5|0xCE|0xC6|0xE9 } "08";
    56 rw HorizontalPosition "fq" "FF" { value: 0x00..=0x64 } "64";
    56 rw Width "fs" "FF" { value: 0x00..=0x64 } "64";
    56 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    55 rw Sleep "ff" "FF" { value: 0x00..=0x08 } "08";
    55 rw PowerOnDelay "fh" "FF" { value: 0x00..=0x64 } "64";
    55 rw AutoOff "fg" "FF" { value: 0x00..=0x01 } "01";
    55 rw Dpm "fj" "FF" { value: 0x00..=0x01 } "01";
    55 rw Speaker "dv" "FF" { value: 0x00..=0x01 } "01";
    55 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    55 rw KeyLock "km" "FF" { value: 0x00..=0x01 } "01";
    55 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    55 ro Abnormal "kz" "FF" { value: 0x00..=0x04|0x08..=0x09 } "04";
    55 rw Ism "jp" "FF" { value: 0x08|0x20 } "08";
    55 rw EnergySaving "jq" "FF" { value: 0x00..=0x05 } "05";
    55 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    55 rw PcControl "dt" "FF" { value: 0x00..=0x01 } "01";
    55 rw PcPower "ds" "FF" { value: 0x00..=0x01 } "01";
    55 rw PictureMode "dx" "FF" { value: 0x00..=0x07 } "07";
    55 rw SoundMode "dy" "FF" { value: 0x01..=0x07 } "07";
    55 rw Language "fi" "FF" { value: 0x00..=0x12 } "12";
    55 wo Reset "fk" "FF" { value: 0x00..=0x02 } "02";
    55 rw StandbyLight "fo" "FF" { value: 0x00..=0x01 } "01";
    55 rw PowerLight "fp" "FF" { value: 0x00..=0x01 } "01";
    58 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04|0x06|0x09|0x10..=0x1F } "02";
    56 rw OffSchedule "fc" "FF" { value: 0x00..=0x01 } "01";
    56 rw OnSchedule "fb" "FF" { value: 0x00..=0x01 } "01";
    56 rw VerticalPosition "fr" "FF" { value: 0x00..=0x64 } "64";
    68 rw Input "xb" "FF" { value: 0x20|0x60|0x70|0x80|0x90..=0x91|0xA0..=0xA1|0xB0|0xC0|0xD0 } "20";
    68 wo TimerInput "fu" "FF" { value: 0x20|0x60|0x70|0x90..=0x91|0xB0|0xC0 } "20";
    62 wo Priorities "mj" "FF" { port1: 0x60|0x70|0x90..=0x91|0xC0, port2: 0x60|0x70|0x90..=0x91|0xC0, port3: 0x60|0x70|0x90..=0x91|0xC0, port4: 0x60|0x70|0x90..=0x91|0xC0, port5: 0x60|0x70|0x90..=0x91|0xC0 } "60 70 90 91 C0";
    65 rw Date "fa" "FF" { since_2012: 0x00..=0x1C, month: 0x01..=0x0C, day: 0x01..=0x1F } "1C 0C 1F";
    65 rw Time "fx" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, second: 0x00..=0x3B } "17 3B 3B";
    56 wo TimerOn "fd" "FF" { repeat: 0x01..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "0C 17 3B";
    56 wo TimerOff "fe" "FF" { repeat: 0x01..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "0C 17 3B";
}
include!("diagnostics.rs");
const SLOTS: u8 = 7;
include!("indexed.rs");
