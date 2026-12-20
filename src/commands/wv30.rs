//! [LG Monitor Signage 47WV30MS/BR/BS owner’s manual](https://archive.org/download/manualsonline-id-cef7f218-0b1e-4da0-87cb-d157647a2db4/cef7f218-0b1e-4da0-87cb-d157647a2db4.pdf).
//! RS-232 Control, pp.64–79. The per-command pages take precedence over the
//! summary list on pp.65–66, which swaps the fd and fe timers.
use super::*;
const MAX_ID: u16 = 255;
macro_rules! source {
    () => {
        "LG Monitor Signage 47WV30MS/BR/BS owner’s manual"
    };
}
framing!(9600, false, "", "");
records! {
    68 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    68 rw EnergySaving "jq" "FF" { value: 0x00..=0x03|0x05 } "05";
    68 rw PictureMode "dx" "FF" { value: 0x00..=0x04 } "04";
    68 rw Input "xb" "FF" { value: 0x20|0x40|0x60|0x70|0x80|0x90|0xA0 } "A0";
    68 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04|0x09|0x10..=0x1F } "02";
    69 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    69 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    69 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    69 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    69 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    69 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    70 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    70 rw SoundMode "dy" "FF" { value: 0x01..=0x05 } "05";
    70 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    70 rw VerticalPosition "fr" "FF" { value: 0x23..=0x41 } "41";
    70 rw Width "fs" "FF" { value: 0x00..=0x64 } "64";
    70 rw HorizontalPosition "fq" "FF" { value: 0x00..=0x64 } "64";
    71 rw Date "fa" "FF" { since_2010: 0x00..=0x14, month: 0x01..=0x0C, day: 0x01..=0x1F } "14 0C 1F";
    71 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    71 rw Speaker "dv" "FF" { value: 0x00..=0x01 } "01";
    71 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    71 rw Bass "ks" "FF" { value: 0x00..=0x64 } "64";
    71 rw Treble "kr" "FF" { value: 0x00..=0x64 } "64";
    72 rw TimerOff "fe" "FF" { repeat: 0x00..=0x06, hour: 0x00..=0x17, minute: 0x00..=0x3B } "06 17 3B";
    72 rw TimerOn "fd" "FF" { repeat: 0x00..=0x06, hour: 0x00..=0x17, minute: 0x00..=0x3B } "06 17 3B";
    72 rw Time "fx" "FF" { hour: 0x00..=0x17, minute: 0x01..=0x3B, second: 0x01..=0x3B } "17 3B 3B";
    73 rw AutomaticStandby "mn" "FF" { value: 0x00..=0x01 } "01";
    73 rw Sleep "ff" "FF" { value: 0x00..=0x08 } "08";
    73 rw PowerOnDelay "fh" "FF" { value: 0x00..=0x64 } "64";
    73 rw TimerInput "fu" "FF" { value: 0x20|0x40|0x60|0x70|0x90 } "90";
    74 rw Dpm "fj" "FF" { value: 0x00..=0x01 } "01";
    74 rw FailOver "mi" "FF" { value: 0x00..=0x02 } "02";
    74 rw Ism "jp" "FF" { value: 0x01|0x02|0x04|0x08 } "08";
    74 rw AutoOff "fg" "FF" { value: 0x00..=0x01 } "01";
    74 rw Language "fi" "FF" { value: 0x00..=0x0A } "0A";
    75 wo Reset "fk" "FF" { value: 0x00..=0x03 } "03";
    75 rw TileId "di" "FF" { value: 0x01..=0xE1 } "E1";
    75 wo TileMode "dd" "FF" { columns_rows: 0x00..=0xFF } "FF";
    75 ro TileStatus "dz" "FF" { enabled: 0x00..=0x01, columns: 0x01..=0x0F, rows: 0x01..=0x0F } "01 0F 0F";
    75 wo Priorities "mj" "FF" { port1: 0x60|0x70|0x90, port2: 0x60|0x70|0x90, port3: 0x60|0x70|0x90 } "60 70 90";
    76 rw TileX "de" "FF" { value: 0x00..=0x64 } "64";
    76 rw TileY "df" "FF" { value: 0x23..=0x41 } "41";
    76 ro FanStatus "dw" "FF" { value: 0x00..=0xFF } "FF";
    76 rw TileWidth "dg" "FF" { value: 0x00..=0x64 } "64";
    76 rw NaturalMode "dj" "FF" { value: 0x00..=0x01 } "01";
    76 rw FanControl "do" "FF" { value: 0x00..=0x02 } "02";
    77 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    77 wo Key "mc" "FF" { code: 0x02..=0x03|0x06..=0x09|0x0B|0x10..=0x19|0x28|0x40..=0x41|0x43..=0x44|0x4D|0x5B|0x61|0x63|0x71..=0x72|0x79|0x7B|0x8E..=0x8F|0x95|0x99|0xB0..=0xB1|0xBA|0xC4..=0xC5|0xE0..=0xE1 } "08";
    77 ro Temperature "dn" "FF" { value: 0x00..=0xFF } "FF";
    78 rw BlueGain "jo" "FF" { value: 0x00..=0xFE } "FE";
    78 rw GreenGain "jn" "FF" { value: 0x00..=0xFE } "FE";
    78 rw RedGain "jm" "FF" { value: 0x00..=0xFE } "FE";
}
include!("diagnostics.rs");
