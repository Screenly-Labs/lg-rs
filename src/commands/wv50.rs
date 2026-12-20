//! [LG Monitor Signage 47WV50BR/MS/BS owner’s manual](https://archive.org/download/manualsonline-id-bd93b832-641e-4ac7-bc5e-0d0cffd92b9d/bd93b832-641e-4ac7-bc5e-0d0cffd92b9d.pdf).
//! Controlling the Multiple Product, pp.66–83, IR codes p.65.
//! The three-byte `dn` reply (`Temperatures`) names no fields here. The sibling
//! [49XF3C/55XF3C/55XS2C owner’s manual](https://web.archive.org/web/20230628214737/https://www.lg.com/us/support/products/documents/English%28US%29.pdf)
//! p.34 defines Data1 as the exit (top) sensor, Data2 the entrance (bottom)
//! sensor and Data3 the main board, with the count varying by model.
use super::*;
const MAX_ID: u16 = 255;
macro_rules! source {
    () => {
        "LG Monitor Signage 47WV50BR/MS/BS owner’s manual"
    };
}
framing!(9600, false, "", "");
records! {
    70 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    70 rw Input "xb" "FF" { value: 0x20|0x40|0x60|0x70|0x80|0x90..=0x91|0xA0..=0xA1|0xB0|0xC0|0xD0 } "91";
    70 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04|0x09|0x10..=0x1F } "02";
    70 rw EnergySaving "jq" "FF" { value: 0x00..=0x05 } "05";
    70 rw PictureMode "dx" "FF" { value: 0x00..=0x04 } "04";
    70 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    71 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    71 rw Sharpness "kk" "FF" { value: 0x00..=0x64 } "64";
    71 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    71 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    71 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    71 rw HorizontalPosition "fq" "FF" { value: 0x00..=0x64 } "64";
    72 rw VerticalPosition "fr" "FF" { value: 0x00..=0x64 } "64";
    72 rw Width "fs" "FF" { value: 0x00..=0x64 } "64";
    72 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    72 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    72 rw SoundMode "dy" "FF" { value: 0x01..=0x05 } "05";
    72 rw Treble "kr" "FF" { value: 0x00..=0x64 } "64";
    73 rw Bass "ks" "FF" { value: 0x00..=0x64 } "64";
    73 rw Speaker "dv" "FF" { value: 0x00..=0x01 } "01";
    73 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    73 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    73 rw Date "fa" "FF" { since_2010: 0x00..=0x14, month: 0x01..=0x0C, day: 0x01..=0x1F } "14 0C 1F";
    73 rw Time "fx" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, second: 0x00..=0x3B } "17 3B 3B";
    74 wo TimerOff "fe" "FF" { repeat: 0x00..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    74 wo TimerOn "fd" "FF" { repeat: 0x00..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    75 wo TimerInput "fu" "FF" { value: 0x20|0x40|0x60|0x70|0x90..=0x91|0xB0|0xC0 } "60";
    75 wo ChangeTimerInput "fu" "FF" { slot: 0xF1..=0xF7, port: 0x20|0x40|0x60|0x70|0x90..=0x91|0xB0|0xC0 } "F3 20";
    75 rw Sleep "ff" "FF" { value: 0x00..=0x08 } "08";
    75 rw PowerOnDelay "fh" "FF" { value: 0x00..=0x64 } "64";
    75 rw AutomaticStandby "mn" "FF" { value: 0x00..=0x01 } "01";
    76 rw AutoOff "fg" "FF" { value: 0x00..=0x01 } "01";
    76 rw Language "fi" "FF" { value: 0x00..=0x12 } "12";
    76 rw StandbyLight "fo" "FF" { value: 0x00..=0x01 } "01";
    76 rw PowerLight "fp" "FF" { value: 0x00..=0x01 } "01";
    76 rw Ism "jp" "FF" { value: 0x01|0x02|0x04|0x08 } "08";
    76 rw FailOver "mi" "FF" { value: 0x00..=0x02 } "02";
    77 wo Reset "fk" "FF" { value: 0x00..=0x03 } "03";
    77 wo TileMode "dd" "FF" { rows_columns: 0x00..=0xFF } "FF";
    77 ro TileStatus "dz" "FF" { enabled: 0x00..=0x01, rows: 0x00..=0x0F, columns: 0x00..=0x0F } "01 0F 0F";
    77 rw TileId "di" "FF" { value: 0x01..=0xE1 } "E1";
    77 rw TileX "de" "FF" { value: 0x00..=0x32 } "32";
    78 rw TileY "df" "FF" { value: 0x00..=0x32 } "32";
    78 rw TileWidth "dg" "FF" { value: 0x00..=0x32 } "32";
    78 rw TileHeight "dh" "FF" { value: 0x00..=0x32 } "32";
    78 rw NaturalMode "dj" "FF" { value: 0x00..=0x01 } "01";
    78 rw Dpm "fj" "FF" { value: 0x00..=0x07 } "07";
    78 rw FanControl "do" "FF" { value: 0x00..=0x03 } "03";
    79 ro FanStatus "dw" "FF" { value: 0x00..=0x02 } "02";
    79 ro Temperature "dn" "FF" { value: 0x00..=0xFF } "FF";
    79 ro Temperatures "dn" "FF" { top: 0x00..=0xFF, bottom: 0x00..=0xFF, main: 0x00..=0xFF } "FF FF FF";
    79 rw KeyLock "km" "FF" { value: 0x00..=0x01 } "01";
    79 wo Key "mc" "FF" { code: 0x02..=0x03|0x06..=0x09|0x0B|0x10..=0x19|0x28|0x2F|0x32|0x3F|0x40..=0x41|0x43..=0x44|0x4D|0x5B|0x5F|0x61|0x63|0x71..=0x72|0x79|0x7B|0x7E|0x8E..=0x8F|0x95|0x99|0xAA|0xB0..=0xB1|0xBA|0xC4..=0xC5|0xDC|0xE0..=0xE1 } "08";
    79 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    80 rw RedGain "jm" "FF" { value: 0x00..=0xFE } "FE";
    80 rw GreenGain "jn" "FF" { value: 0x00..=0xFE } "FE";
    80 rw BlueGain "jo" "FF" { value: 0x00..=0xFE } "FE";
    80 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    81 rw PcControl "dt" "FF" { value: 0x00..=0x01 } "01";
    81 rw PcPower "ds" "FF" { value: 0x00..=0x01 } "01";
    81 rw BrightnessScheduling "sm" "FF" { value: 0x00..=0x01 } "01";
    81 wo BrightnessSchedule "ss" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, backlight: 0x00..=0x64 } "07 1E 46";
    82 ro BrightnessReading "mu" "FF" { backlight: 0x00..=0x64, ca_high: 0x00..=0xFF, ca_low: 0x00..=0xFF, blu1_high: 0x00..=0xFF, blu1_low: 0x00..=0xFF, blu2_high: 0x00..=0xFF, blu2_low: 0x00..=0xFF } "64 FF FF FF FF FF FF";
    82 ro LuminanceFault "sv 05" "FF" { value: 0x00..=0x03 } "03";
    82 ro ActiveSensor "sv 06" "FF" { value: 0x00..=0x01 } "01";
    82 ro TemperatureSensors "sv 07" "FF" { value: 0x00..=0x07 } "07";
    82 ro LastTemperatures "sv 08" "FF" { top: 0x00..=0xFF, bottom: 0x00..=0xFF, main: 0x00..=0xFF } "FF FF FF";
    82 ro FanSpeed "sv 09" "FF" { high: 0x00..=0x20, low: 0x00..=0xFF } "20 D0" where |v: &FanSpeed| u16::from_be_bytes([v.high, v.low]) <= 0x20D0;
    83 rw BluMaintenance "mt" "FF" { value: 0x00..=0x01 } "01";
    83 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
}
include!("diagnostics.rs");
const SLOTS: u8 = 7;
include!("indexed.rs");

/// Fail-over priority list (mj), one to five inputs. 47WV50 p.77. Select
/// custom fail-over first. The number of inputs depends on the model.
pub fn priorities(ports: &[u8]) -> Result<Request<Vec<u8>>> {
    if ports.is_empty()
        || ports.len() > 5
        || !ports
            .iter()
            .all(|p| matches!(p, 0x60 | 0x70 | 0x90 | 0x91 | 0xC0))
    {
        return Err(Error::InvalidField("priority input"));
    }
    Ok(Request::new(
        "mj",
        pack(ports, " "),
        variable::list,
        true,
        MAX_ID,
    ))
}
/// Read one of six brightness schedule entries (ss F1–F6). 47WV50 p.81.
/// The acknowledgement may repeat the index before hour, minute and backlight.
pub fn brightness_at(slot: Slot) -> Result<Request<BrightnessSchedule>> {
    Ok(Request::new(
        "ss",
        format!("F{} FF FF", slot.index(6)?),
        |s| {
            let entry = if s.len() == 8 { s.get(2..) } else { Some(s) };
            BrightnessSchedule::parse(entry.ok_or(Error::InvalidReply)?)
        },
        false,
        MAX_ID,
    ))
}
/// Delete brightness schedule entries (ss E0–E6). 47WV50 p.81.
pub fn delete_brightness(target: Delete) -> Result<Request<()>> {
    Ok(Request::new(
        "ss",
        format!("{:02X} FF FF", target.code(6)?),
        |_| Ok(()),
        true,
        MAX_ID,
    ))
}
