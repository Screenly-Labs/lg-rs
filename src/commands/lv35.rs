//! [LG Monitor Signage 47LV35A/55LV35A owner’s manual](https://archive.org/download/manualsonline-id-20a5711c-0b77-44d9-8444-06c26f5dfe13/20a5711c-0b77-44d9-8444-06c26f5dfe13.pdf).
//! RS-232C on pp.53–66, IR codes p.52. `ke` 00 mutes and 01 unmutes.
//! `dd` packs rows then columns.
//! The three-byte `dn` reply (`Temperatures`) names no fields here. The sibling
//! [49XF3C/55XF3C/55XS2C owner’s manual](https://web.archive.org/web/20230628214737/https://www.lg.com/us/support/products/documents/English%28US%29.pdf)
//! p.34 defines Data1 as the exit (top) sensor, Data2 the entrance (bottom)
//! sensor and Data3 the main board, with the count varying by model.
use super::*;
const MAX_ID: u16 = 1000;
macro_rules! source {
    () => {
        "LG Monitor Signage LV35A owner’s manual"
    };
}
framing!(9600, false, "", "");
records! {
    57 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    57 rw Input "xb" "FF" { value: 0x60|0x90|0xA0 } "60";
    57 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04|0x06|0x09|0x10..=0x1F } "02";
    57 rw EnergySaving "jq" "FF" { value: 0x00..=0x05 } "05";
    57 rw PictureMode "dx" "FF" { value: 0x00..=0x06|0x08 } "08";
    57 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    58 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    58 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    58 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    58 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    58 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    58 rw HorizontalPosition "fq" "FF" { value: 0x00..=0x64 } "64";
    59 rw VerticalPosition "fr" "FF" { value: 0x00..=0x64 } "64";
    59 rw HorizontalSize "fs" "FF" { value: 0x00..=0x64 } "64";
    59 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    59 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    59 rw SoundMode "dy" "FF" { value: 0x01..=0x05|0x07 } "07";
    59 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    60 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    60 rw Date "fa" "FF" { since_2010: 0x00..=0x1E, month: 0x01..=0x0C, day: 0x01..=0x1F } "1E 0C 1F";
    60 rw Time "fx" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, second: 0x00..=0x3B } "17 3B 3B";
    60 rw OffSchedule "fc" "FF" { value: 0x00..=0x01 } "01";
    60 rw OnSchedule "fb" "FF" { value: 0x00..=0x01 } "01";
    61 wo TimerOff "fe" "FF" { repeat: 0x01..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    61 wo TimerOn "fd" "FF" { repeat: 0x01..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    62 wo TimerInput "fu" "FF" { value: 0x60|0x90 } "60";
    62 rw AutomaticStandby "mn" "FF" { value: 0x00..=0x03 } "03";
    62 rw AutoOff "fg" "FF" { value: 0x00..=0x01 } "01";
    62 rw Language "fi" "FF" { value: 0x00..=0x11 } "11";
    62 rw Ism "jp" "FF" { value: 0x08|0x20 } "20";
    63 wo Reset "fk" "FF" { value: 0x00..=0x02 } "02";
    63 ro Temperature "dn" "FF" { value: 0x00..=0xFF } "FF";
    63 ro Temperatures "dn" "FF" { top: 0x00..=0xFF, bottom: 0x00..=0xFF, main: 0x00..=0xFF } "FF FF FF";
    63 wo Key "mc" "FF" { code: 0x02..=0x03|0x06..=0x09|0x0B|0x10..=0x19|0x28|0x2F|0x32|0x3F..=0x41|0x43..=0x44|0x4D|0x5B|0x5F|0x61|0x63|0x71..=0x72|0x79|0x7B|0x7E|0x8E..=0x8F|0x95|0x99|0xAA|0xB0..=0xB1|0xBA|0xC4..=0xC5|0xDC|0xE0..=0xE1 } "08";
    64 rw PowerOnDelay "fh" "FF" { seconds: 0x00..=0x64 } "64";
    64 rw RedGain "jm" "FF" { value: 0x00..=0xFE } "FE";
    64 rw GreenGain "jn" "FF" { value: 0x00..=0xFE } "FE";
    64 rw BlueGain "jo" "FF" { value: 0x00..=0xFE } "FE";
    64 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    64 rw ScreenOff "kd" "FF" { value: 0x00..=0x01 } "01";
    65 wo TileMode "dd" "FF" { rows_columns: 0x00..=0xFF } "FF";
    65 ro TileStatus "dz" "FF" { enabled: 0x00..=0x01, rows: 0x00..=0x0F, columns: 0x00..=0x0F } "01 0F 0F";
    65 rw TileId "di" "FF" { value: 0x01..=0xE1 } "E1";
    65 rw TileX "de" "FF" { value: 0x00..=0x32 } "32";
    65 rw TileY "df" "FF" { value: 0x00..=0x32 } "32";
    65 rw TileWidth "dg" "FF" { value: 0x00..=0x32 } "32";
    66 rw TileHeight "dh" "FF" { value: 0x00..=0x32 } "32";
    66 rw NaturalMode "dj" "FF" { value: 0x00..=0x01 } "01";
}
include!("diagnostics.rs");
include!("schedule.rs");
impl TileMode {
    /// Rows in the first nibble, columns in the second (Tile Mode, p.65).
    pub fn grid(columns: u8, rows: u8) -> Result<Self> {
        if columns > 15 || rows > 15 {
            return Err(Error::InvalidField("tile grid"));
        }
        Ok(Self {
            rows_columns: rows << 4 | columns,
        })
    }
}
