//! [LG Digital Signage webOS 3.0 User Guide (43SM5C)](https://www.laptopsdirect.co.uk/PDFs/43SM5C_1_Original.pdf?v=3).
//! Commands 01–94, pp.38–61. Printed and PDF page numbers coincide.
use super::variable::*;
use super::*;
use std::net::Ipv4Addr;
const MAX_ID: u16 = 1000;
macro_rules! source {
    () => {
        "LG Digital Signage webOS 3.0 User Guide (43SM5C)"
    };
}
framing!(9600, false, "", "");
records! {
    42 rw Power "ka" "FF" { state: 0x00..=0x01 } "01";
    42 rw Input "xb" "FF" { value: 0x20|0x40|0x60|0x70|0x80|0x90..=0x92|0x95|0x98|0xA0..=0xA2|0xA5|0xA8|0xC0|0xD0|0xE0..=0xE2 } "98";
    42 rw Aspect "kc" "FF" { value: 0x01..=0x02|0x04|0x06|0x09|0x10..=0x1F|0x21|0x30..=0x31 } "31";
    42 rw EnergySaving "jq" "FF" { value: 0x00..=0x05 } "05";
    43 rw PictureMode "dx" "FF" { value: 0x00..=0x06|0x08..=0x09|0x10..=0x11 } "11";
    43 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    43 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    43 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    43 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    43 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    43 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    44 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    44 rw SoundMode "dy" "FF" { value: 0x01..=0x05|0x07 } "07";
    44 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    44 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    44 rw Date "fa" "FF" { since_2010: 0x04..=0x1B, month: 0x01..=0x0C, day: 0x01..=0x1F } "1B 0C 1F";
    44 rw ClockMode "fa" "00 FF" { selector: 0x00, manual: 0x00..=0x01 } "00 01";
    44 rw Time "fx" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, second: 0x00..=0x3B } "17 3B 3B";
    45 rw OffSchedule "fc" "FF" { value: 0x00..=0x01 } "01";
    45 rw OnSchedule "fb" "FF" { value: 0x00..=0x01 } "01";
    45 wo TimerOff "fe" "FF" { repeat: 0x01..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    46 wo TimerOn "fd" "FF" { repeat: 0x01..=0x0C, hour: 0x00..=0x17, minute: 0x00..=0x3B } "04 02 03";
    46 wo TimerInput "fu" "FF" { value: 0x40|0x60|0x70|0xA0..=0xA2|0xA5|0xA8|0xD0 } "A8";
    47 rw NoSignalPowerOff "fg" "FF" { value: 0x00..=0x01 } "01";
    47 rw AutoPowerOff "mn" "FF" { value: 0x00..=0x01 } "01";
    47 rw Language "fi" "FF" { value: 0x00..=0x12 } "12";
    48 wo Reset "fk" "FF" { value: 0x00..=0x02 } "02";
    48 ro Temperature "dn" "FF" { value: 0x00..=0xFF } "FF";
    48 wo Key "mc" "FF" { code: 0x02..=0x03|0x06..=0x09|0x0B|0x10..=0x19|0x28|0x2F|0x32|0x3F..=0x41|0x43..=0x44|0x4D|0x5B|0x5F|0x61|0x63|0x71..=0x72|0x79|0x7B..=0x7C|0x7E|0x8E..=0x8F|0x95..=0x97|0x99|0xB0..=0xB1|0xBA|0xC4..=0xC5|0xDC|0xE0..=0xE1 } "97";
    48 rw RedGain "jm" "FF" { value: 0x00..=0xFE } "FE";
    49 rw GreenGain "jn" "FF" { value: 0x00..=0xFE } "FE";
    49 rw BlueGain "jo" "FF" { value: 0x00..=0xFE } "FE";
    49 rw RedOffset "sx" "FF" { value: 0x00..=0x7F } "7F";
    49 rw GreenOffset "sy" "FF" { value: 0x00..=0x7F } "7F";
    49 rw BlueOffset "sz" "FF" { value: 0x00..=0x7F } "7F";
    49 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    50 rw ScreenOff "kd" "FF" { value: 0x00..=0x01 } "01";
    50 wo TileMode "dd" "FF" { columns_rows: 0x00..=0xFF } "FF";
    50 ro TileStatus "dz" "FF" { enabled: 0x00..=0x01, columns: 0x00..=0x0F, rows: 0x00..=0x0F } "01 0F 0F";
    50 rw TileId "di" "FF" { value: 0x01..=0xE1 } "E1";
    50 rw NaturalMode "dj" "FF" { value: 0x00..=0x01 } "01";
    50 rw Dpm "fj" "FF" { value: 0x00..=0x07 } "07";
    51 rw KeyLock "km" "FF" { value: 0x00..=0x01 } "01";
    51 rw PowerOnDelay "fh" "FF" { seconds: 0x00..=0xFA } "FA";
    51 rw FailOver "mi" "FF" { value: 0x00..=0x02 } "02";
    52 rw RemoteLock "tp" "FF" { value: 0x00..=0x02 } "02";
    52 rw LocalLock "to" "FF" { value: 0x00..=0x02 } "02";
    52 ro Signal "sv 02" "FF" { present: 0x00..=0x01 } "01";
    52 ro PowerStatus "sv 03" "FF" { value: 0x00..=0x03 } "03";
    52 ro LuminanceFault "sv 05" "FF" { value: 0x00..=0x03 } "03";
    52 ro ActiveSensor "sv 06" "FF" { value: 0x00..=0x01 } "01";
    52 ro TemperatureSensors "sv 07" "FF" { mask: 0x00..=0x07 } "07";
    52 ro LastTemperatures "sv 08" "FF" { top: 0x00..=0xFF, bottom: 0x00..=0xFF, main: 0x00..=0xFF } "FF FF FF";
    52 ro FanSpeed "sv 09" "FF" { high: 0x00..=0xFF, low: 0x00..=0xFF } "20 08";
    52 ro ScreenFault "sv 10" "FF" { value: 0x00|0x07 } "07";
    53 rw PmMode "sn 0C" "FF" { value: 0x00..=0x03 } "03";
    53 rw Ism "jp" "FF" { value: 0x01|0x02|0x04|0x08|0x20|0x80|0x90..=0x91 } "91";
    53 rw ScreenFaultDetection "tz" "FF" { value: 0x00..=0x01 } "01";
    53 rw Speaker "dv" "FF" { value: 0x00..=0x01 } "01";
    53 wo DaylightSaving "sd" "FF" { boundary: 0x01..=0x02, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "02 0C 06 06 17";
    53 wo DaylightOff "sd" "FF" { off: 0x00, month: 0xFF, week: 0xFF, weekday: 0xFF, hour: 0xFF } "00 FF FF FF FF";
    53 ro DaylightStart "sd" "01 FF FF FF FF" { boundary: 0x01, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "01 0C 06 06 17";
    53 ro DaylightEnd "sd" "02 FF FF FF FF" { boundary: 0x02, month: 0x01..=0x0C, week: 0x01..=0x06, weekday: 0x00..=0x06, hour: 0x00..=0x17 } "02 0C 06 06 17";
    54 wo ApplyNetwork "sn 82" "FF" { target: 0x80..=0x81 } "81";
    54 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    54 rw HorizontalPosition "fq" "FF" { value: 0x00..=0x64 } "64";
    55 rw VerticalPosition "fr" "FF" { value: 0x00..=0x64 } "64";
    55 rw HorizontalSize "fs" "FF" { value: 0x00..=0x64 } "64";
    55 rw PowerOnStatus "tr" "FF" { value: 0x00..=0x02 } "02";
    55 rw WakeOnLan "fw" "FF" { value: 0x00..=0x01 } "01";
    55 rw IntelligentAuto "ti" "FF" { value: 0x00..=0x01 } "01";
    55 rw OsdRotation "th" "FF" { value: 0x00..=0x03 } "03";
    56 rw InitialSettingsReset "tn" "FF" { value: 0x00..=0x01 } "01";
    56 rw TimeSync "sn 16" "FF" { value: 0x00..=0x01 } "01";
    56 rw ContentSync "tg" "FF" { value: 0x00..=0x01 } "01";
    56 rw Pivot "ta" "FF" { value: 0x00..=0x01 } "01";
    56 rw StudioMode "sn 83" "FF" { value: 0x00..=0x01 } "01";
    56 rw LanChain "sn 84" "FF" { value: 0x00..=0x01 } "01";
    56 rw ContentRotation "sn 85" "FF" { value: 0x00..=0x03 } "03";
    57 rw DpmWake "sn 0B" "FF" { value: 0x00..=0x01 } "01";
    57 rw ScanInversion "sn 87" "FF" { value: 0x00..=0x01 } "01";
    57 rw Beacon "sn 88" "FF" { value: 0x00..=0x01 } "01";
    57 rw RotationAspect "sn 89" "FF" { original: 0x00..=0x01 } "01";
    57 rw BrightnessScheduling "sm" "FF" { value: 0x00..=0x01 } "01";
    58 wo BrightnessSchedule "ss" "FF" { hour: 0x00..=0x17, minute: 0x00..=0x3B, backlight: 0x00..=0x64 } "07 1E 46";
    58 wo MultiScreen "xc" "FF" { layout: 0x10|0x22..=0x24, main: 0x20|0x40|0x60|0x80|0x90..=0x92|0x95|0x98|0xC0, sub1: 0x20|0x40|0x60|0x80|0x90..=0x92|0x95|0x98|0xC0, sub2: 0x20|0x40|0x60|0x80|0x90..=0x92|0x95|0x98|0xC0, sub3: 0x20|0x40|0x60|0x80|0x90..=0x92|0x95|0x98|0xC0 } "24 90 91 98 C0";
    58 wo PaneAspect "xd" "FF" { pane: 0x01..=0x04, original: 0x00..=0x01 } "04 01";
    59 wo PaneBlank "xe" "FF" { pane: 0x01..=0x04, state: 0x00..=0x01 } "04 01";
    59 rw AlwaysOff "sn 0D" "FF" { value: 0x00..=0x01 } "01";
    59 rw Freeze "kx" "FF" { value: 0x00..=0x01 } "01";
    59 rw WirelessWake "sn 90" "FF" { value: 0x00..=0x01 } "01";
    59 rw JustScan "sn 91" "FF" { value: 0x00..=0x01 } "01";
    59 rw HolidayMode "sn 1A" "FF" { value: 0x00..=0x01 } "01";
    60 wo HolidaySchedule "sn 1B" "FF" { start_month: 0x01..=0x0C, start_day: 0x01..=0x1F, end_month: 0x01..=0x0C, end_day: 0x01..=0x1F } "01 07 0C 18";
    60 rw DualScreenOff "sn 92" "FF" { value: 0x00..=0x02 } "02";
    60 rw FanControl "do" "FF" { value: 0x00..=0x03 } "03";
    60 ro FanStatus "dw" "FF" { state: 0x00..=0x02, faults: 0x00..=0x05 } "00 05";
    61 ro BrightnessReading "mu" "FF" { pwm: 0x00..=0x64, ca_high: 0x00..=0xFF, ca_low: 0x00..=0xFF, blu1_high: 0x00..=0xFF, blu1_low: 0x00..=0xFF, blu2_high: 0x00..=0xFF, blu2_low: 0x00..=0xFF } "64 FF FF FF FF FF FF";
    61 rw BluMaintenance "mt" "FF" { value: 0x00..=0x01 } "01";
    61 rw PowerIndicator "fo" "FF" { value: 0x00..=0x01 } "01";
    61 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
}
include!("diagnostics.rs");
const SLOTS: u8 = 7;
include!("indexed.rs");
include!("network.rs");
include!("brightness.rs");
include!("tile.rs");
include!("failover.rs");
fn priority_port(v: u8) -> bool {
    matches!(v, 0x40 | 0x60 | 0x70 | 0x90..=0x92 | 0x95 | 0x98 | 0xc0)
}
impl Power {
    /// Power command 01, p.42.
    pub const OFF: Self = Self { state: 0 };
    /// Power command 01, p.42.
    pub const ON: Self = Self { state: 1 };
}
impl Freeze {
    /// Screen Video Freeze, p.59: data 00 turns the freeze function on.
    pub const ON: Self = Self { value: 0 };
    /// Screen Video Freeze, p.59: data 01 turns the freeze function off.
    pub const OFF: Self = Self { value: 1 };
}
/// Add an On Timer Input schedule with a DTV-format code (`fu`, p.46). The
/// guide accepts DTV or PC codes but acknowledges in PC format (“both 0x90
/// and 0xA0 can be input, while 0xA0 is printed”). The DTV/PC pairs follow
/// Select Input (p.42): 90/A0, 91/A1, 92/A2, 95/A5 and 98/A8. The reply must
/// carry the paired PC code.
pub fn timer_input_dtv(code: u8) -> Result<Request<TimerInput>> {
    fn pc(s: &str, wanted: u8) -> Result<TimerInput> {
        TimerInput::parse(s).and_then(|v| {
            if v.value == wanted {
                Ok(v)
            } else {
                Err(Error::InvalidReply)
            }
        })
    }
    let decode: fn(&str) -> Result<TimerInput> = match code {
        0x90 => |s| pc(s, 0xA0),
        0x91 => |s| pc(s, 0xA1),
        0x92 => |s| pc(s, 0xA2),
        0x95 => |s| pc(s, 0xA5),
        0x98 => |s| pc(s, 0xA8),
        _ => return Err(Error::InvalidField("DTV timer input")),
    };
    Ok(
        Request::new("fu", format!("{code:02X}"), decode, false, MAX_ID).profile(
            BAUD,
            UNSUPPORTED,
            omit_address("fu"),
            fixed_address("fu"),
        ),
    )
}
#[doc=concat!("Read one holiday entry (sn 1B). ",source!(),", Holiday Schedule p.60. The acknowledgement layout for reads is not specified, so the ASCII body is preserved.")]
pub fn holiday_at(slot: Slot) -> Result<Request<String>> {
    Ok(Request::new(
        "sn 1B",
        format!("F{} FF FF FF", slot.index(7)?),
        text,
        false,
        MAX_ID,
    ))
}
#[doc=concat!("Read all holiday entries (sn 1B FF FF FF FF). ",source!(),", Holiday Schedule p.60. The ASCII body is preserved.")]
pub fn holiday_list() -> Request<String> {
    Request::new("sn 1B", "FF FF FF FF".into(), text, false, MAX_ID)
}
#[doc=concat!("Delete holiday entries (sn 1B). ",source!(),", Holiday Schedule p.60.")]
pub fn delete_holiday(target: Delete) -> Result<Request<()>> {
    Ok(Request::new(
        "sn 1B",
        format!("{:02X} FF FF FF", target.code(7)?),
        |_| Ok(()),
        true,
        MAX_ID,
    ))
}
/// Check the status 09, p.52: the manual gives a fan speed range of 0 to 8200.
impl FanSpeed {
    /// Combine the upper and lower bytes.
    pub fn value(self) -> u16 {
        u16::from(self.high) << 8 | u16::from(self.low)
    }
}
