//! [LG BE320-SD DLP projector owner’s manual P/N SAC30190915 Rev. A (archive.org PDF)](https://archive.org/download/manualzilla-id-7206291/7206291.pdf).
//! RS232 pin assignments on PDF p.46 and the RS232 Protocol Function List on
//! PDF pp.47–49 (printed pp.46–48). The PDF text layer drops several digits,
//! so the tables were read from the rendered pages.
//!
//! The frame matches [`super::bx286`]: `~`, a two-digit projector ID (00 for
//! all), the decimal command number, a space, the data and CR, at 9600 bps
//! 8N1 with no flow control, and the projector returns `P` or `F` with no
//! documented terminator (p.47). The command set differs from BX286. Read
//! replies start with `OK`; their lengths vary and no terminator is given,
//! so [`Query::decode`] takes a complete reply from the caller.
use crate::{Error, Result};
use std::io::{Read, Write};

/// Baud rate, PDF p.47.
pub const BAUD: u32 = 9600;

/// Numeric settings with their command number and range, PDF pp.47–48.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// `~XX21`, 0–100.
    Brightness,
    /// `~XX22`, 0–100.
    Contrast,
    /// `~XX23`, 0–31.
    Sharpness,
    /// `~XX45`, 0–100.
    Saturation,
    /// `~XX44`, 0–100.
    Hue,
    /// `~XX24`, −50 to 50.
    RedGain,
    /// `~XX25`, −50 to 50.
    GreenGain,
    /// `~XX26`, −50 to 50.
    BlueGain,
    /// `~XX27`, −50 to 50.
    RedBias,
    /// `~XX28`, −50 to 50.
    GreenBias,
    /// `~XX29`, −50 to 50.
    BlueBias,
    /// `~XX30`, −50 to 50.
    CyanGain,
    /// `~XX31`, −50 to 50.
    YellowGain,
    /// `~XX32`, −50 to 50.
    MagentaGain,
    /// `~XX34`, BrilliantColor 0–10.
    BrilliantColor,
    /// `~XX61`, 0–3.
    Overscan,
    /// `~XX62`, −20 to 100.
    DigitalZoom,
    /// `~XX63`, −50 to 50.
    HImageShift,
    /// `~XX64`, −50 to 50.
    VImageShift,
    /// `~XX66`, −40 to 40.
    VKeystone,
    /// `~XX73`, signal clock −5 to 5.
    Clock,
    /// `~XX74`, 0–31.
    Phase,
    /// `~XX75`, −5 to 5.
    HPosition,
    /// `~XX76`, −5 to 5.
    VPosition,
    /// `~XX106`, auto power off 0–180 minutes.
    AutoPowerOff,
    /// `~XX107`, sleep 0–360 minutes in steps of 30.
    Sleep,
}

impl Level {
    fn spec(self) -> (u8, i16, i16) {
        use Level::*;
        match self {
            Brightness => (21, 0, 100),
            Contrast => (22, 0, 100),
            Sharpness => (23, 0, 31),
            Saturation => (45, 0, 100),
            Hue => (44, 0, 100),
            RedGain => (24, -50, 50),
            GreenGain => (25, -50, 50),
            BlueGain => (26, -50, 50),
            RedBias => (27, -50, 50),
            GreenBias => (28, -50, 50),
            BlueBias => (29, -50, 50),
            CyanGain => (30, -50, 50),
            YellowGain => (31, -50, 50),
            MagentaGain => (32, -50, 50),
            BrilliantColor => (34, 0, 10),
            Overscan => (61, 0, 3),
            DigitalZoom => (62, -20, 100),
            HImageShift => (63, -50, 50),
            VImageShift => (64, -50, 50),
            VKeystone => (66, -40, 40),
            Clock => (73, -5, 5),
            Phase => (74, 0, 31),
            HPosition => (75, -5, 5),
            VPosition => (76, -5, 5),
            AutoPowerOff => (106, 0, 180),
            Sleep => (107, 0, 360),
        }
    }
}

/// The “SEND to projector” operations, PDF pp.47–48. Selections use the
/// table’s 1-based data values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// `~XX00 1`, also accepted in standby.
    PowerOn,
    /// `~XX00 0`.
    PowerOff,
    /// `~XX01 1`.
    Auto,
    /// `~XX04 1` still, `0` unstill.
    Still(bool),
    /// `~XX05 1`.
    ZoomPlus,
    /// `~XX06 1`.
    ZoomMinus,
    /// `~XX07 1`.
    Up,
    /// `~XX08 1`.
    Down,
    /// `~XX09 1`.
    Left,
    /// `~XX10 1`.
    Right,
    /// `~XX12 5`.
    Rgb,
    /// `~XX12 10`.
    Video,
    /// `~XX20 n`: 1 Presentation, 2 High-Bright, 3 Classroom, 4 Movie,
    /// 5 sRGB, 6 Blackboard, 7 User1, 8 User2.
    PictureMode(u8),
    /// A numeric [`Level`].
    Set(Level, i16),
    /// `~XX33 1`, color settings reset.
    ColorReset,
    /// `~XX35 n`: 1 Film, 2 Video, 3 Graphics, 4 PC, 5 Blackboard.
    Gamma(u8),
    /// `~XX36 n`: 1 Warm, 2 Medium, 3 Cool.
    ColorTemperature(u8),
    /// `~XX37 n`: 1 Auto, 2 RGB, 3 YUV.
    ColorSpace(u8),
    /// `~XX60 n`: 1 4:3, 2 16:9, 3 16:10, 4 15:9, 5 5:4, 6 Native, 7 Auto.
    Aspect(u8),
    /// `~XX70 n`, language 1 (English) to 20 (Indonesia).
    Language(u8),
    /// `~XX71 n`: 1 Front-Desktop, 2 Rear-Desktop, 3 Front-Ceiling,
    /// 4 Rear-Ceiling.
    Orientation(u8),
    /// `~XX72 n`: 1 Top Left, 2 Top Right, 3 Centre, 4 Bottom Left,
    /// 5 Bottom Right.
    MenuLocation(u8),
    /// `~XX82 1`/`0`, logo on or off.
    Logo(bool),
    /// `~XX100 1`/`0`.
    InputSearch(bool),
    /// `~XX101 1` high speed, `0` auto.
    FanHighSpeed(bool),
    /// `~XX102 1`/`0`.
    InformationHide(bool),
    /// `~XX103 1`/`0`.
    ControlPanelLock(bool),
    /// `~XX104 n`: 1 Blue, 2 Black, 3 Red, 4 Green, 5 White.
    BlankColor(u8),
    /// `~XX105 1`/`0`.
    DirectPowerOn(bool),
    /// `~XX109 1`/`0`.
    LampLifeReminder(bool),
    /// `~XX110`: data 0 turns Eco Mode on and 1 turns it off.
    EcoMode(bool),
    /// `~XX111 1`.
    ClearLampHours,
    /// `~XX112 1`.
    Reset,
    /// `~XX113 n`: 0 off, 1 4 h, 2 6 h, 3 8 h.
    AutoStandby(u8),
    /// `~XX114 1` normal, `0` power-saving standby.
    StandbyNormal(bool),
}

fn pick(v: u8, lo: u8, hi: u8) -> Result<String> {
    if v < lo || v > hi {
        Err(Error::InvalidLevel)
    } else {
        Ok(v.to_string())
    }
}

impl Command {
    fn parts(self) -> Result<(u8, String)> {
        use Command::*;
        let b = |on: bool| if on { "1" } else { "0" }.to_string();
        let one = || "1".to_string();
        Ok(match self {
            PowerOn => (0, one()),
            PowerOff => (0, "0".into()),
            Auto => (1, one()),
            Still(on) => (4, b(on)),
            ZoomPlus => (5, one()),
            ZoomMinus => (6, one()),
            Up => (7, one()),
            Down => (8, one()),
            Left => (9, one()),
            Right => (10, one()),
            Rgb => (12, "5".into()),
            Video => (12, "10".into()),
            PictureMode(v) => (20, pick(v, 1, 8)?),
            Set(level, v) => {
                let (number, lo, hi) = level.spec();
                if v < lo || v > hi || (level == Level::Sleep && v % 30 != 0) {
                    return Err(Error::InvalidLevel);
                }
                (number, v.to_string())
            }
            ColorReset => (33, one()),
            Gamma(v) => (35, pick(v, 1, 5)?),
            ColorTemperature(v) => (36, pick(v, 1, 3)?),
            ColorSpace(v) => (37, pick(v, 1, 3)?),
            Aspect(v) => (60, pick(v, 1, 7)?),
            Language(v) => (70, pick(v, 1, 20)?),
            Orientation(v) => (71, pick(v, 1, 4)?),
            MenuLocation(v) => (72, pick(v, 1, 5)?),
            Logo(on) => (82, b(on)),
            InputSearch(on) => (100, b(on)),
            FanHighSpeed(on) => (101, b(on)),
            InformationHide(on) => (102, b(on)),
            ControlPanelLock(on) => (103, b(on)),
            BlankColor(v) => (104, pick(v, 1, 5)?),
            DirectPowerOn(on) => (105, b(on)),
            LampLifeReminder(on) => (109, b(on)),
            EcoMode(on) => (110, b(!on)),
            ClearLampHours => (111, one()),
            Reset => (112, one()),
            AutoStandby(v) => (113, pick(v, 0, 3)?),
            StandbyNormal(on) => (114, b(on)),
        })
    }
    /// Encode `~`, the projector ID (0 for all, 1–99), the command number,
    /// a space, the data and CR.
    pub fn encode(self, id: u8) -> Result<Vec<u8>> {
        let (number, data) = self.parts()?;
        frame(id, number, &data)
    }
    /// Decode the one-byte return: `P` pass, `F` fail.
    pub fn decode(reply: &[u8]) -> Result<()> {
        match reply {
            b"P" => Ok(()),
            b"F" => Err(Error::NegativeAck),
            _ => Err(Error::InvalidReply),
        }
    }
    /// Write the command and read the one-byte return.
    pub fn execute(self, id: u8, port: &mut (impl Read + Write)) -> Result<()> {
        port.write_all(&self.encode(id)?)?;
        port.flush()?;
        let mut b = [0];
        port.read_exact(&mut b)?;
        Self::decode(&b)
    }
}

fn frame(id: u8, number: u8, data: &str) -> Result<Vec<u8>> {
    if id > 99 {
        return Err(Error::InvalidId);
    }
    Ok(format!("~{id:02}{number:02} {data}\r").into_bytes())
}

/// The “READ from projector” operations, PDF p.49.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Query {
    /// `~XX121 1`, `OKn`: 0 no signal, 5 RGB, 10 Video.
    InputSource,
    /// `~XX122 1`, `OKddd`.
    SoftwareVersion,
    /// `~XX123 1`, `OKn`: 0 no signal, 1–8 as [`Command::PictureMode`].
    PictureMode,
    /// `~XX124 1`, `OKn`: 0 off, 1 on. Also answered in standby.
    PowerState,
    /// `~XX125 1`, `OKn`.
    Brightness,
    /// `~XX126 1`, `OKn`.
    Contrast,
    /// `~XX127 1`, `OKn`: 0–6 for 4:3, 16:9, 16:10, 15:9, 5:4, Native, Auto.
    Aspect,
    /// `~XX128 1`, `OKn`: 0 Warm, 1 Medium, 2 Cool.
    ColorTemperature,
    /// `~XX129 1`, `OKn`: 0–3 as [`Command::Orientation`] minus one.
    Orientation,
    /// `~XX150 1`, `OKabbbbccddde`.
    Information,
    /// `~XX108 1`, `OKbbbb`.
    LampHoursNormal,
    /// `~XX108 2`, `OKbbbbb`.
    LampHoursEco,
    /// `~XX108 3`, `OKbbbbb`.
    OperatingHours,
}

/// A decoded read reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    Value(u16),
    Version(String),
    Information {
        power: bool,
        lamp_hours: u16,
        /// 0 no signal, 5 RGB, 10 Video.
        source: u8,
        version: String,
        /// 0 no signal, 1–8 as [`Command::PictureMode`].
        display_mode: u8,
    },
}

fn digits(s: &str) -> Result<u16> {
    if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) {
        s.parse().map_err(|_| Error::InvalidReply)
    } else {
        Err(Error::InvalidReply)
    }
}

impl Query {
    /// Encode the read request.
    pub fn encode(self, id: u8) -> Result<Vec<u8>> {
        use Query::*;
        let (number, data) = match self {
            InputSource => (121, "1"),
            SoftwareVersion => (122, "1"),
            PictureMode => (123, "1"),
            PowerState => (124, "1"),
            Brightness => (125, "1"),
            Contrast => (126, "1"),
            Aspect => (127, "1"),
            ColorTemperature => (128, "1"),
            Orientation => (129, "1"),
            Information => (150, "1"),
            LampHoursNormal => (108, "1"),
            LampHoursEco => (108, "2"),
            OperatingHours => (108, "3"),
        };
        frame(id, number, data)
    }
    /// Decode a complete reply, `OK` and the payload, or `F`.
    pub fn decode(self, reply: &[u8]) -> Result<Reply> {
        use Query::*;
        if reply == b"F" {
            return Err(Error::NegativeAck);
        }
        let s = std::str::from_utf8(reply).map_err(|_| Error::InvalidReply)?;
        let s = s.strip_prefix("OK").ok_or(Error::InvalidReply)?;
        let value = |max: u16| -> Result<Reply> {
            let v = digits(s)?;
            if v > max {
                Err(Error::InvalidReply)
            } else {
                Ok(Reply::Value(v))
            }
        };
        match self {
            InputSource => match digits(s)? {
                v @ (0 | 5 | 10) => Ok(Reply::Value(v)),
                _ => Err(Error::InvalidReply),
            },
            SoftwareVersion if s.len() == 3 => Ok(Reply::Version(s.into())),
            SoftwareVersion => Err(Error::InvalidReply),
            PictureMode => value(8),
            PowerState => value(1),
            Brightness | Contrast => value(100),
            Aspect => value(6),
            ColorTemperature => value(2),
            Orientation => value(3),
            LampHoursNormal if s.len() == 4 => value(9999),
            LampHoursEco | OperatingHours if s.len() == 5 => value(u16::MAX),
            LampHoursNormal | LampHoursEco | OperatingHours => Err(Error::InvalidReply),
            Information => {
                if s.len() != 11 {
                    return Err(Error::InvalidReply);
                }
                let power = match &s[0..1] {
                    "0" => false,
                    "1" => true,
                    _ => return Err(Error::InvalidReply),
                };
                let source = match &s[5..7] {
                    "00" => 0,
                    "05" => 5,
                    "10" => 10,
                    _ => return Err(Error::InvalidReply),
                };
                let display_mode = digits(&s[10..11])? as u8;
                if display_mode > 8 {
                    return Err(Error::InvalidReply);
                }
                Ok(Reply::Information {
                    power,
                    lamp_hours: digits(&s[1..5])?,
                    source,
                    version: s[7..10].into(),
                    display_mode,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Command::*;

    fn hex(s: &str) -> Vec<u8> {
        s.split(' ')
            .map(|b| u8::from_str_radix(b, 16).unwrap())
            .collect()
    }

    #[test]
    fn frames() {
        // HEX column, PDF pp.47–49, with XX = 00.
        for (command, bytes) in [
            (PowerOn, "7E 30 30 30 30 20 31 0D"),
            (PowerOff, "7E 30 30 30 30 20 30 0D"),
            (Still(false), "7E 30 30 30 34 20 30 0D"),
            (Right, "7E 30 30 31 30 20 31 0D"),
            (Rgb, "7E 30 30 31 32 20 35 0D"),
            (Video, "7E 30 30 31 32 20 31 30 0D"),
            (PictureMode(8), "7E 30 30 32 30 20 38 0D"),
            (Set(Level::Brightness, 100), "7E 30 30 32 31 20 31 30 30 0D"),
            (Set(Level::RedGain, -50), "7E 30 30 32 34 20 2D 35 30 0D"),
            (
                Set(Level::DigitalZoom, -20),
                "7E 30 30 36 32 20 2D 32 30 0D",
            ),
            (
                Set(Level::AutoPowerOff, 180),
                "7E 30 30 31 30 36 20 31 38 30 0D",
            ),
            (Set(Level::Sleep, 360), "7E 30 30 31 30 37 20 33 36 30 0D"),
            (ColorReset, "7E 30 30 33 33 20 31 0D"),
            (Aspect(7), "7E 30 30 36 30 20 37 0D"),
            (Language(10), "7E 30 30 37 30 20 31 30 0D"),
            (Logo(true), "7E 30 30 38 32 20 31 0D"),
            (AutoStandby(3), "7E 30 30 31 31 33 20 33 0D"),
            (EcoMode(true), "7E 30 30 31 31 30 20 30 0D"),
            (EcoMode(false), "7E 30 30 31 31 30 20 31 0D"),
            (Reset, "7E 30 30 31 31 32 20 31 0D"),
        ] {
            assert_eq!(command.encode(0).unwrap(), hex(bytes), "{command:?}");
        }
        // ASCII column where the HEX column disagrees (pp.48): Language 11
        // to 20 and Logo off.
        assert_eq!(Language(20).encode(0).unwrap(), b"~0070 20\r");
        assert_eq!(Logo(false).encode(0).unwrap(), b"~0082 0\r");
        assert_eq!(LampLifeReminder(false).encode(0).unwrap(), b"~00109 0\r");
        assert_eq!(
            Query::Information.encode(0).unwrap(),
            hex("7E 30 30 31 35 30 20 31 0D")
        );
        assert_eq!(
            Query::OperatingHours.encode(0).unwrap(),
            hex("7E 30 30 31 30 38 20 33 0D")
        );
        assert!(matches!(
            Set(Level::Sleep, 45).encode(0),
            Err(Error::InvalidLevel)
        ));
        assert!(matches!(Aspect(8).encode(0), Err(Error::InvalidLevel)));
        assert!(matches!(PowerOn.encode(100), Err(Error::InvalidId)));
    }

    #[test]
    fn replies() {
        assert!(Command::decode(b"P").is_ok());
        assert!(matches!(Command::decode(b"F"), Err(Error::NegativeAck)));
        assert_eq!(
            Query::InputSource.decode(b"OK10").unwrap(),
            Reply::Value(10)
        );
        assert!(Query::InputSource.decode(b"OK3").is_err());
        assert_eq!(
            Query::Brightness.decode(b"OK100").unwrap(),
            Reply::Value(100)
        );
        assert_eq!(
            Query::SoftwareVersion.decode(b"OKA01").unwrap(),
            Reply::Version("A01".into())
        );
        assert_eq!(
            Query::LampHoursEco.decode(b"OK01234").unwrap(),
            Reply::Value(1234)
        );
        assert!(Query::LampHoursNormal.decode(b"OK01234").is_err());
        assert_eq!(
            Query::Information.decode(b"OK1012305A018").unwrap(),
            Reply::Information {
                power: true,
                lamp_hours: 123,
                source: 5,
                version: "A01".into(),
                display_mode: 8
            }
        );
        assert!(matches!(
            Query::PowerState.decode(b"F"),
            Err(Error::NegativeAck)
        ));
    }
}
