//! [LG Monitor Signage 32–65SE3B/SE3KB and 43–55SL5B owner’s manual (PDF pages)](https://www.appliancesdirect.co.uk/PDFs/55SE3KB_UserManual1.PDF).
//! RS-232C on PDF pp.70–84, IR codes pp.68–69. The
//! [42/49/55SH7DB owner’s manual](https://archive.org/download/manualsonline-id-46c801fb-1336-4b2f-b009-c45c5b255ace/46c801fb-1336-4b2f-b009-c45c5b255ace.pdf)
//! repeats the same command reference and IR table on PDF pp.54–70 (printed
//! pp.29–45, fourteen PDF pages earlier), so this profile covers both.
//! `ke` 00 mutes and 01 unmutes. `dd` packs rows then columns.
//! The three-byte `dn` reply (`Temperatures`) names no fields here. The sibling
//! [49XF3C/55XF3C/55XS2C owner’s manual](https://web.archive.org/web/20230628214737/https://www.lg.com/us/support/products/documents/English%28US%29.pdf)
//! p.34 defines Data1 as the exit (top) sensor, Data2 the entrance (bottom)
//! sensor and Data3 the main board, with the count varying by model.
use super::*;
const MAX_ID: u16 = 1000;
macro_rules! source {
    () => {
        "LG Monitor Signage SE3B/SE3KB/SL5B owner’s manual (PDF pages)"
    };
}
framing!(9600, false, "", "");
records! {
    75 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    75 rw Input "xb" "FF" { value: 0x60|0x70|0x80|0x90|0xA0 } "60";
    75 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04|0x06|0x09|0x10..=0x1F } "02";
    75 rw EnergySaving "jq" "FF" { value: 0x00..=0x05 } "05";
    75 rw PictureMode "dx" "FF" { value: 0x00..=0x06|0x08|0x11 } "11";
    75 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    76 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    76 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    76 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    76 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    76 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    76 rw HorizontalPosition "fq" "FF" { value: 0x00..=0x64 } "64";
    77 rw VerticalPosition "fr" "FF" { value: 0x00..=0x64 } "64";
    77 rw HorizontalSize "fs" "FF" { value: 0x00..=0x64 } "64";
    77 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    77 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    77 rw SoundMode "dy" "FF" { value: 0x01..=0x05|0x07 } "07";
    77 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    78 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    78 rw Date "fa" "FF" { since_2010: 0x00..=0x14, month: 0x01..=0x0C, day: 0x01..=0x1F } "14 0C 1F";
    78 rw Time "fx" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, second: 0x00..=0x3B } "17 3B 3B";
    78 rw OffSchedule "fc" "FF" { value: 0x00..=0x01 } "01";
    78 rw OnSchedule "fb" "FF" { value: 0x00..=0x01 } "01";
    79 wo TimerOff "fe" "FF" { repeat: 0x01..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    79 wo TimerOn "fd" "FF" { repeat: 0x01..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    80 wo TimerInput "fu" "FF" { value: 0x60|0x70|0x90 } "60";
    80 rw AutomaticStandby "mn" "FF" { value: 0x00..=0x03 } "03";
    80 rw AutoOff "fg" "FF" { value: 0x00..=0x01 } "01";
    80 rw Language "fi" "FF" { value: 0x00..=0x12 } "12";
    81 wo Reset "fk" "FF" { value: 0x00..=0x02 } "02";
    81 ro Temperature "dn" "FF" { value: 0x00..=0xFF } "FF";
    81 ro Temperatures "dn" "FF" { top: 0x00..=0xFF, bottom: 0x00..=0xFF, main: 0x00..=0xFF } "FF FF FF";
    81 wo Key "mc" "FF" { code: 0x02..=0x03|0x06..=0x09|0x0B|0x10..=0x19|0x28|0x2F|0x3F..=0x41|0x43..=0x44|0x4D|0x53|0x5B|0x5F|0x61|0x63|0x71..=0x72|0x79|0x7B|0x7E|0x8E..=0x8F|0x95|0x99|0xAA|0xB0..=0xB1|0xBA|0xC4..=0xC5|0xDC|0xE0..=0xE1 } "08";
    82 rw RedGain "jm" "FF" { value: 0x00..=0xFE } "FE";
    82 rw GreenGain "jn" "FF" { value: 0x00..=0xFE } "FE";
    82 rw BlueGain "jo" "FF" { value: 0x00..=0xFE } "FE";
    82 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    82 rw ScreenOff "kd" "FF" { value: 0x00..=0x01 } "01";
    82 wo TileMode "dd" "FF" { rows_columns: 0x00..=0xFF } "FF";
    83 ro TileStatus "dz" "FF" { enabled: 0x00..=0x01, rows: 0x00..=0x0F, columns: 0x00..=0x0F } "01 0F 0F";
    83 rw TileId "di" "FF" { value: 0x01..=0xE1 } "E1";
    83 rw TileX "de" "FF" { value: 0x00..=0x32 } "32";
    83 rw TileY "df" "FF" { value: 0x00..=0x32 } "32";
    83 rw TileWidth "dg" "FF" { value: 0x00..=0x32 } "32";
    83 rw TileHeight "dh" "FF" { value: 0x00..=0x32 } "32";
    84 rw NaturalMode "dj" "FF" { value: 0x00..=0x01 } "01";
}
include!("diagnostics.rs");
include!("schedule.rs");
impl TileMode {
    /// Rows in the first nibble, columns in the second (Tile Mode, PDF p.82).
    pub fn grid(columns: u8, rows: u8) -> Result<Self> {
        if columns > 15 || rows > 15 {
            return Err(Error::InvalidField("tile grid"));
        }
        Ok(Self {
            rows_columns: rows << 4 | columns,
        })
    }
}
