//! [LG M4210N-B21 user’s guide (PDF pages)](https://archive.org/download/manualzilla-id-7229449/7229449.pdf).
//! The Tiling and PC commands print request frames ending in x; the codec uses CR.
//! Command 05 maps 0 to mute on (volume off), so `AudioEnabled` 1 means sound on.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG M4210N-B21 user’s guide (PDF pages)"
    };
}
framing!(9600, true, "", "dd");
records! {
    44 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    44 rw Input "kb" "FF" { value: 0x01|0x07|0x09 } "09";
    45 rw Aspect "kc" "FF" { value: 0x08..=0x09 } "09";
    45 rw ScreenMute "kd" "FF" { value: 0x00..=0x01 } "01";
    46 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    46 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    47 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    47 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    48 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    48 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    48 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    49 rw ColorTemperature "ku" "FF" { value: 0x00..=0x02 } "02";
    49 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    50 rw RedGain "jw" "FF" { value: 0x00..=0x64 } "64";
    50 rw GreenGain "jy" "FF" { value: 0x00..=0x64 } "64";
    50 rw BlueGain "jz" "FF" { value: 0x00..=0x64 } "64";
    51 rw TileMode "dd" "FF" { value: 0x00|0x12..=0x14|0x21..=0x24|0x31..=0x34|0x41..=0x44 } "44";
    51 rw TileX "de" "FF" { value: 0x00..=0x64 } "64";
    52 rw TileY "df" "FF" { value: 0x00..=0x64 } "64";
    52 rw TileWidth "dg" "FF" { value: 0x00..=0x64 } "64";
    52 rw TileHeight "dh" "FF" { value: 0x00..=0x64 } "64";
    53 rw TileId "di" "FF" { value: 0x00..=0x10 } "10";
    53 ro Temperature "dn" "FF" { value: 0x00..=0xFF } "FF";
    53 rw Inverter "dr" "FF" { value: 0x00..=0x01 } "01";
    54 rw PcPower "ds" "FF" { value: 0x00..=0x01 } "01";
    54 rw PcControl "dt" "FF" { value: 0x00..=0x01 } "01";
    54 rw ExternalInput "xb" "FF" { value: 0x01|0x06|0x08 } "08";
}
