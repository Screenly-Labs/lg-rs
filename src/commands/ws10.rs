//! [LG Monitor Signage 42/47/55WS10 owner’s manual](https://archive.org/download/manualsonline-id-fafefd8c-df00-4907-80eb-82719a4d9f83/fafefd8c-df00-4907-80eb-82719a4d9f83.pdf).
//! Controlling the Multiple Product, pp.68–83, IR codes p.67.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG Monitor Signage 42/47/55WS10 owner’s manual"
    };
}
framing!(9600, false, "", "");
records! {
    72 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    72 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    72 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04|0x09|0x10..=0x1F } "02";
    72 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    72 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    73 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    73 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    73 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    73 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    73 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    73 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    74 rw KeyLock "km" "FF" { value: 0x00..=0x01 } "01";
    74 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    74 rw Treble "kr" "FF" { value: 0x00..=0x64 } "64";
    74 ro Abnormal "kz" "FF" { value: 0x00..=0x04|0x08..=0x09 } "09";
    74 rw Bass "ks" "FF" { value: 0x00..=0x64 } "64";
    75 rw RedGain "jm" "FF" { value: 0x00..=0xFE } "FE";
    75 rw Ism "jp" "FF" { value: 0x01|0x02|0x04|0x08 } "08";
    75 rw GreenGain "jn" "FF" { value: 0x00..=0xFE } "FE";
    75 rw EnergySaving "jq" "FF" { value: 0x00..=0x05 } "05";
    75 rw BlueGain "jo" "FF" { value: 0x00..=0xFE } "FE";
    75 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    76 wo Key "mc" "FF" { code: 0x02..=0x03|0x06..=0x09|0x0B|0x10..=0x19|0x28|0x40..=0x41|0x43..=0x44|0x4D|0x5A..=0x5B|0x61|0x63|0x71..=0x72|0x76..=0x77|0x79|0x7B|0x8E..=0x8F|0x95|0x99|0xAF|0xB0..=0xB1|0xBA|0xBF|0xC4..=0xC6|0xCE|0xD5|0xE0..=0xE1|0xE9 } "08";
    76 rw AutomaticStandby "mn" "FF" { value: 0x00..=0x01 } "01";
    76 rw FailOver "mi" "FF" { value: 0x00..=0x02 } "02";
    76 ro TileStatus "dz" "FF" { enabled: 0x00..=0x01, columns: 0x00..=0x0F, rows: 0x00..=0x0F } "01 0F 0F";
    77 rw TileMode "dd" "FF" { value: 0x00|0x11..=0x15|0x21..=0x25|0x31..=0x35|0x41..=0x45|0x51..=0x55 } "55";
    77 rw TileWidth "dg" "FF" { value: 0x00..=0x64 } "64";
    77 rw TileHeight "dh" "FF" { value: 0x00..=0x64 } "64";
    77 rw TileY "df" "FF" { value: 0x00..=0x14 } "14";
    77 rw TileX "de" "FF" { value: 0x00..=0x14 } "14";
    77 rw TileId "di" "FF" { value: 0x01..=0x19 } "19";
    78 rw NaturalMode "dj" "FF" { value: 0x00..=0x01 } "01";
    78 ro FanStatus "dw" "FF" { value: 0x00..=0x02 } "02";
    78 rw SoundMode "dy" "FF" { value: 0x01..=0x05 } "05";
    78 rw PictureMode "dx" "FF" { value: 0x00..=0x04 } "04";
    78 ro Temperature "dn" "FF" { value: 0x00..=0xFF } "FF";
    79 ro Lamp "dp" "FF" { value: 0x00..=0x02 } "02";
    79 rw AutoSleep "fg" "FF" { value: 0x00..=0x01 } "01";
    79 rw PowerOnDelay "fh" "FF" { value: 0x00..=0x64 } "64";
    79 rw Sleep "ff" "FF" { value: 0x00..=0x08 } "08";
    79 rw Speaker "dv" "FF" { value: 0x00..=0x01 } "01";
    80 wo Reset "fk" "FF" { value: 0x00..=0x03 } "03";
    80 rw PowerIndicator "fo" "FF" { value: 0x00..=0x01 } "01";
    80 rw Dpm "fj" "FF" { value: 0x00..=0x01 } "01";
    80 rw Language "fi" "FF" { value: 0x00..=0x12 } "12";
    81 rw TimerOff "fe" "FF" { repeat: 0x00..=0x06, hour: 0x00..=0x17, minute: 0x00..=0x3B } "06 17 3B";
    81 rw Time "fx" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, second: 0x00..=0x3B } "17 3B 3B";
    81 rw Date "fa" "FF" { since_2010: 0x00..=0x14, month: 0x01..=0x0C, day: 0x01..=0x1F } "14 0C 1F";
    82 rw TimerOn "fd" "FF" { repeat: 0x00..=0x06, hour: 0x00..=0x17, minute: 0x00..=0x3B } "06 17 3B";
    82 rw TimerInput "fu" "FF" { value: 0x20|0x40|0x60|0x70|0x90|0xC0 } "C0";
    82 rw Width "fs" "FF" { value: 0x00..=0x64 } "64";
    82 rw VerticalPosition "fr" "FF" { value: 0x23..=0x41 } "41";
    82 rw HorizontalPosition "fq" "FF" { value: 0x00..=0x64 } "64";
    83 rw Input "xb" "FF" { value: 0x20|0x40|0x60|0x70|0x90|0xA0|0xC0|0xD0 } "D0";
    83 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
}
include!("diagnostics.rs");

/// Fail-over priorities 1–4 (mj), 42/47/55WS10 p.76. Select manual fail-over
/// first. The acknowledgement template lists only three fields, so the reply
/// is returned as a list of whatever inputs the display echoes.
pub fn priorities(ports: [u8; 4]) -> Result<Request<Vec<u8>>> {
    if !ports.iter().all(|p| matches!(p, 0x60 | 0x70 | 0x90 | 0xC0)) {
        return Err(Error::InvalidField("priority input"));
    }
    Ok(Request::new(
        "mj",
        pack(&ports, " "),
        variable::list,
        true,
        MAX_ID,
    ))
}
