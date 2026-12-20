//! [LG Monitor Signage 42LS75A/49LS75A/55LS75A owner’s manual (PDF pages)](https://archive.org/download/manualsonline-id-e14f5ee1-f4fb-4e49-82c2-4ae8e23a6c1d/e14f5ee1-f4fb-4e49-82c2-4ae8e23a6c1d.pdf).
//! RS-232C on PDF pp.57–70, IR codes pp.55–56. `ke` 00 mutes and 01 unmutes.
//! `dd` packs columns then rows. `mn` is titled Auto Power Off (4 Hours).
use super::*;
const MAX_ID: u16 = 1000;
macro_rules! source {
    () => {
        "LG Monitor Signage LS75A owner’s manual (PDF pages)"
    };
}
framing!(9600, false, "", "");
records! {
    61 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    61 rw Input "xb" "FF" { value: 0x70|0x80|0x90|0xA0|0x91|0xA1|0xC0|0xD0 } "91";
    61 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04|0x06|0x09|0x10..=0x1F } "02";
    61 rw EnergySaving "jq" "FF" { value: 0x00..=0x05 } "05";
    61 rw PictureMode "dx" "FF" { value: 0x00..=0x06|0x08 } "08";
    61 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    62 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    62 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    62 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    62 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    62 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    62 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    63 rw SoundMode "dy" "FF" { value: 0x01..=0x05|0x07 } "07";
    63 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    63 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    63 rw Date "fa" "FF" { since_2010: 0x04..=0x1B, month: 0x01..=0x0C, day: 0x01..=0x1F } "1B 0C 1F";
    63 rw Time "fx" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, second: 0x00..=0x3B } "17 3B 3B";
    63 rw OffSchedule "fc" "FF" { value: 0x00..=0x01 } "01";
    63 rw OnSchedule "fb" "FF" { value: 0x00..=0x01 } "01";
    64 wo TimerOff "fe" "FF" { repeat: 0x01..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    64 wo TimerOn "fd" "FF" { repeat: 0x01..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    65 wo TimerInput "fu" "FF" { value: 0x70|0x90|0x91|0xC0 } "90";
    65 rw NoSignalPowerOff "fg" "FF" { value: 0x00..=0x01 } "01";
    65 rw AutomaticStandby "mn" "FF" { value: 0x00..=0x01 } "01";
    65 rw Language "fi" "FF" { value: 0x00..=0x12 } "12";
    66 wo Reset "fk" "FF" { value: 0x00|0x02 } "02";
    66 ro Temperature "dn" "FF" { value: 0x00..=0xFF } "FF";
    66 wo Key "mc" "FF" { code: 0x02..=0x03|0x06..=0x09|0x0B|0x10..=0x19|0x28|0x2F|0x32|0x3F..=0x41|0x43..=0x44|0x4D|0x5B|0x5F|0x61|0x63|0x71..=0x72|0x79|0x7B..=0x7C|0x7E|0x8E..=0x8F|0x95|0x99|0xB0..=0xB1|0xBA|0xC4..=0xC5|0xDC|0xE0..=0xE1 } "08";
    67 rw RedGain "jm" "FF" { value: 0x00..=0xFE } "FE";
    67 rw GreenGain "jn" "FF" { value: 0x00..=0xFE } "FE";
    67 rw BlueGain "jo" "FF" { value: 0x00..=0xFE } "FE";
    67 rw RedOffset "sx" "FF" { value: 0x00..=0x7F } "7F";
    67 rw GreenOffset "sy" "FF" { value: 0x00..=0x7F } "7F";
    67 rw BlueOffset "sz" "FF" { value: 0x00..=0x7F } "7F";
    68 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    68 rw ScreenOff "kd" "FF" { value: 0x00..=0x01 } "01";
    68 wo TileMode "dd" "FF" { columns_rows: 0x00..=0xFF } "FF";
    68 ro TileStatus "dz" "FF" { enabled: 0x00..=0x01, columns: 0x00..=0x0F, rows: 0x00..=0x0F } "01 0F 0F";
    68 rw TileId "di" "FF" { value: 0x01..=0xE1 } "E1";
    68 rw NaturalMode "dj" "FF" { value: 0x00..=0x01 } "01";
    69 rw Dpm "fj" "FF" { value: 0x00..=0x07 } "07";
    69 rw KeyLock "km" "FF" { value: 0x00..=0x01 } "01";
    69 rw PowerOnDelay "fh" "FF" { seconds: 0x00..=0xFA } "FA";
    69 rw FailOver "mi" "FF" { value: 0x00..=0x02 } "02";
    69 wo Priorities "mj" "FF" { port1: 0x70|0x90|0x91|0xC0, port2: 0x70|0x90|0x91|0xC0, port3: 0x70|0x90|0x91|0xC0, port4: 0x70|0x90|0x91|0xC0 } "70 90 91 C0";
    69 rw RemoteLock "tp" "FF" { value: 0x00..=0x02 } "02";
    70 rw LocalLock "to" "FF" { value: 0x00..=0x02 } "02";
    70 ro Signal "sv 02" "FF" { present: 0x00..=0x01 } "01";
    70 ro ScreenFault "sv 10" "FF" { value: 0x00|0x07 } "07";
    70 rw ScreenFaultDetection "tz" "FF" { value: 0x00..=0x01 } "01";
    70 rw Speaker "dv" "FF" { value: 0x00..=0x01 } "01";
    70 wo DaylightSaving "sd" "FF" { boundary: 0x01..=0x02, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "02 0C 06 06 17";
    70 wo DaylightOff "sd" "FF" { off: 0x00, month: 0xFF, week: 0xFF, weekday: 0xFF, hour: 0xFF } "00 FF FF FF FF";
    70 ro DaylightStart "sd" "01 FF FF FF FF" { boundary: 0x01, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "01 0C 06 06 17";
    70 ro DaylightEnd "sd" "02 FF FF FF FF" { boundary: 0x02, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "02 0C 06 06 17";
}
include!("diagnostics.rs");
include!("schedule.rs");
impl TileMode {
    /// Columns in the first nibble, rows in the second (Tile Mode, PDF p.68).
    pub fn grid(columns: u8, rows: u8) -> Result<Self> {
        if columns > 15 || rows > 15 {
            return Err(Error::InvalidField("tile grid"));
        }
        Ok(Self {
            columns_rows: columns << 4 | rows,
        })
    }
}
