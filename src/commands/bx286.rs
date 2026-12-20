//! [LG BX286-SD RS232 Command Table, BX286 owner’s manual appendix (Projector Central PDF)](https://www.projectorcentral.com/pdf/projector_manual_6391.pdf).
//! PDF pp.55–56, also in the [manualsdir viewer](https://www.manualsdir.com/manuals/387383/lg-bx286.html?page=54)
//! pp.54–55. The Projector ID menu (0–99) is on viewer p.30.
//!
//! This projector uses its own text protocol instead of the two-letter frame:
//! `~`, a two-digit projector ID (01–99, 00 addresses all projectors), the
//! decimal command number, a space, the data and CR, for example
//! `~0000 1` CR for power on (7E 30 30 30 30 20 31 0D). The table lists
//! 9600 bps, 8 data bits, no parity, 1 stop bit, no flow control, and returns
//! `P` for pass and `F` for fail. It gives no terminator for these returns,
//! so [`Command::execute`] reads one byte.
//!
//! Not covered: `~XX150 2` (“Info. to web only”) and the LAN module
//! `Q01`/`S01`/`S02` commands, which address the LAN module rather than the
//! projector.
use crate::{Error, Result};
use std::io::{Read, Write};

/// Baud rate from the command table header, PDF p.55.
pub const BAUD: u32 = 9600;

/// Direct source selection, `~XX12`, PDF p.55.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Hdmi = 1,
    Rgb1 = 5,
    Rgb2 = 6,
    SVideo = 9,
    Video = 10,
}

/// Display mode, `~XX20`, PDF p.55.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayMode {
    Presentation = 1,
    Bright = 2,
    Movie = 3,
    Srgb = 4,
    Customer = 5,
}

/// Color temperature, `~XX36`, PDF p.55.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorTemperature {
    Warm = 1,
    Medium = 2,
    Cold = 3,
}

/// Color space, `~XX37`, PDF p.55.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorSpace {
    Rgb = 1,
    YCbCr = 2,
    YPbPr = 3,
}

/// Format (aspect), `~XX60`, PDF p.55.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    FourThree = 1,
    SixteenNine = 2,
    Native = 6,
}

/// Projection, `~XX71`, PDF p.55.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Projection {
    FrontDesktop = 1,
    RearDesktop = 2,
    FrontCeiling = 3,
    RearCeiling = 4,
}

/// Menu location, `~XX72`, PDF p.55.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuLocation {
    TopLeft = 1,
    TopRight = 2,
    Centre = 3,
    BottomLeft = 4,
    BottomRight = 5,
}

/// The “SEND to projector” operations, PDF pp.55–56. Numeric fields carry
/// the documented range; [`Command::encode`] rejects values outside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// `~XX00 1`.
    PowerOn,
    /// `~XX00 1 ~nnnn`, password 0000–9999.
    PowerOnWithPassword(u16),
    /// `~XX00 0`.
    PowerOff,
    /// `~XX01 1`.
    Resync,
    /// `~XX02 1`/`0`, AV mute on or off.
    AvMute(bool),
    /// `~XX03 1`/`0`, mute on or off.
    Mute(bool),
    /// `~XX04 1`/`0`, freeze or unfreeze.
    Freeze(bool),
    /// `~XX05 1`.
    ZoomPlus,
    /// `~XX06 1`.
    ZoomMinus,
    /// `~XX07 1`, pan up under zoom.
    PanUp,
    /// `~XX08 1`, pan down under zoom.
    PanDown,
    /// `~XX09 1`, pan left under zoom.
    PanLeft,
    /// `~XX10 1`, pan right under zoom.
    PanRight,
    /// `~XX12 n`.
    Source(Source),
    /// `~XX20 n`.
    DisplayMode(DisplayMode),
    /// `~XX21 n`, 0–100.
    Brightness(u8),
    /// `~XX22 n`, 0–100.
    Contrast(u8),
    /// `~XX23 n`, 0–31.
    Sharpness(u8),
    /// `~XX34 n`, BrilliantColor 0–10.
    BrilliantColor(u8),
    /// `~XX36 n`.
    ColorTemperature(ColorTemperature),
    /// `~XX37 n`.
    ColorSpace(ColorSpace),
    /// `~XX44 n`, color (saturation) 0–100.
    Color(u8),
    /// `~XX45 n`, 0–100.
    Tint(u8),
    /// `~XX90 1`/`0`, 3D on or off.
    ThreeD(bool),
    /// `~XX91 1`/`0`, 3D sync invert on or off.
    ThreeDSyncInvert(bool),
    /// `~XX60 n`.
    Format(Format),
    /// `~XX62 n`, −5 to 25.
    Zoom(i8),
    /// `~XX63 n`, −50 to 50.
    HImageShift(i8),
    /// `~XX64 n`, −50 to 50.
    VImageShift(i8),
    /// `~XX66 n`, −40 to 40.
    VKeystone(i8),
    /// `~XX70 n`, language 1 (English) to 20 (Indonesian).
    Language(u8),
    /// `~XX71 n`.
    Projection(Projection),
    /// `~XX72 n`.
    MenuLocation(MenuLocation),
    /// `~XX73 n`, signal frequency −5 to 5.
    Frequency(i8),
    /// `~XX74 n`, phase 0–31.
    Phase(u8),
    /// `~XX75 n`, −5 to 5.
    HPosition(i8),
    /// `~XX76 n`, −5 to 5.
    VPosition(i8),
    /// `~XX79 n`, projector ID 00–99, sent as two digits.
    ProjectorId(u8),
    /// `~XX81 n`, 0–20.
    Volume(u8),
    /// `~XX83 1`.
    LogoCapture,
    /// `~XX88 n`, closed captioning 0 (off) or 1–4 (cc1–cc4).
    ClosedCaptioning(u8),
    /// `~XX100 1`/`0`, source lock on or off.
    SourceLock(bool),
    /// `~XX100 3`.
    NextSource,
    /// `~XX101 1`/`0`.
    HighAltitude(bool),
    /// `~XX103 1`/`0`.
    MenuLock(bool),
    /// `~XX105 1`/`0`.
    DirectPowerOn(bool),
    /// `~XX106 n`, 0 (off), 1–4 (30, 60, 90 or 120 minutes).
    AutoPowerOff(u8),
    /// `~XX110 1` normal or `0` ECO.
    BrightnessModeNormal(bool),
    /// `~XX112 1`.
    Reset,
    /// `~XX113 1`/`0`.
    WakeOnLan(bool),
    /// `~XX114 1`/`0`.
    StandbyRgbOut(bool),
}

fn range<T: PartialOrd + std::fmt::Display>(v: T, lo: T, hi: T) -> Result<String> {
    if v < lo || v > hi {
        Err(Error::InvalidLevel)
    } else {
        Ok(v.to_string())
    }
}

impl Command {
    /// Command number and data text.
    fn parts(self) -> Result<(u8, String)> {
        use Command::*;
        let b = |on: bool| if on { "1" } else { "0" }.to_string();
        let one = || "1".to_string();
        Ok(match self {
            PowerOn => (0, one()),
            PowerOnWithPassword(p) => {
                if p > 9999 {
                    return Err(Error::InvalidLevel);
                }
                (0, format!("1 ~{p:04}"))
            }
            PowerOff => (0, "0".into()),
            Resync => (1, one()),
            AvMute(on) => (2, b(on)),
            Mute(on) => (3, b(on)),
            Freeze(on) => (4, b(on)),
            ZoomPlus => (5, one()),
            ZoomMinus => (6, one()),
            PanUp => (7, one()),
            PanDown => (8, one()),
            PanLeft => (9, one()),
            PanRight => (10, one()),
            Source(s) => (12, (s as u8).to_string()),
            DisplayMode(m) => (20, (m as u8).to_string()),
            Brightness(v) => (21, range(v, 0, 100)?),
            Contrast(v) => (22, range(v, 0, 100)?),
            Sharpness(v) => (23, range(v, 0, 31)?),
            BrilliantColor(v) => (34, range(v, 0, 10)?),
            ColorTemperature(t) => (36, (t as u8).to_string()),
            ColorSpace(c) => (37, (c as u8).to_string()),
            Color(v) => (44, range(v, 0, 100)?),
            Tint(v) => (45, range(v, 0, 100)?),
            ThreeD(on) => (90, b(on)),
            ThreeDSyncInvert(on) => (91, b(on)),
            Format(f) => (60, (f as u8).to_string()),
            Zoom(v) => (62, range(v, -5, 25)?),
            HImageShift(v) => (63, range(v, -50, 50)?),
            VImageShift(v) => (64, range(v, -50, 50)?),
            VKeystone(v) => (66, range(v, -40, 40)?),
            Language(v) => (70, range(v, 1, 20)?),
            Projection(p) => (71, (p as u8).to_string()),
            MenuLocation(m) => (72, (m as u8).to_string()),
            Frequency(v) => (73, range(v, -5, 5)?),
            Phase(v) => (74, range(v, 0, 31)?),
            HPosition(v) => (75, range(v, -5, 5)?),
            VPosition(v) => (76, range(v, -5, 5)?),
            ProjectorId(v) => {
                range(v, 0, 99)?;
                (79, format!("{v:02}"))
            }
            Volume(v) => (81, range(v, 0, 20)?),
            LogoCapture => (83, one()),
            ClosedCaptioning(v) => (88, range(v, 0, 4)?),
            SourceLock(on) => (100, b(on)),
            NextSource => (100, "3".into()),
            HighAltitude(on) => (101, b(on)),
            MenuLock(on) => (103, b(on)),
            DirectPowerOn(on) => (105, b(on)),
            AutoPowerOff(v) => (106, range(v, 0, 4)?),
            BrightnessModeNormal(on) => (110, b(on)),
            Reset => (112, one()),
            WakeOnLan(on) => (113, b(on)),
            StandbyRgbOut(on) => (114, b(on)),
        })
    }
    /// Encode `~`, the projector ID (0 for all, 1–99), the command number,
    /// a space, the data and CR.
    pub fn encode(self, id: u8) -> Result<Vec<u8>> {
        if id > 99 {
            return Err(Error::InvalidId);
        }
        let (number, data) = self.parts()?;
        Ok(format!("~{id:02}{number:02} {data}\r").into_bytes())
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

/// Status reported by `~XX150 1`, PDF p.56.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Information {
    /// `a`: 0 off, 1 on.
    pub power: bool,
    /// `bbbb`: lamp hours.
    pub lamp_hours: u16,
    /// `cc`: 00–05 for None, VGA1, VGA2, S-Video, Video and HDMI.
    pub source: u8,
    /// `dddd`: firmware version, as sent.
    pub firmware: String,
    /// `e`: 0–5 for None, Presentation, Bright, Movie, sRGB and Customer.
    pub display_mode: u8,
}

/// Encode `~XX150 1`, the information read (PDF p.56).
pub fn encode_information(id: u8) -> Result<Vec<u8>> {
    if id > 99 {
        return Err(Error::InvalidId);
    }
    Ok(format!("~{id:02}150 1\r").into_bytes())
}

/// Decode `OKabbbbccdddde` (14 bytes) or `F`.
pub fn decode_information(reply: &[u8]) -> Result<Information> {
    if reply == b"F" {
        return Err(Error::NegativeAck);
    }
    let s = std::str::from_utf8(reply).map_err(|_| Error::InvalidReply)?;
    if s.len() != 14 || !s.starts_with("OK") {
        return Err(Error::InvalidReply);
    }
    let num = |r: std::ops::Range<usize>| -> Result<u16> {
        let t = &s[r];
        if t.bytes().all(|b| b.is_ascii_digit()) {
            t.parse().map_err(|_| Error::InvalidReply)
        } else {
            Err(Error::InvalidReply)
        }
    };
    let power = match &s[2..3] {
        "0" => false,
        "1" => true,
        _ => return Err(Error::InvalidReply),
    };
    let source = num(7..9)? as u8;
    let display_mode = num(13..14)? as u8;
    if source > 5 || display_mode > 5 {
        return Err(Error::InvalidReply);
    }
    Ok(Information {
        power,
        lamp_hours: num(3..7)?,
        source,
        firmware: s[9..13].to_string(),
        display_mode,
    })
}

/// Send `~XX150 1` and read the 14-byte reply, or a lone `F`.
pub fn read_information(id: u8, port: &mut (impl Read + Write)) -> Result<Information> {
    port.write_all(&encode_information(id)?)?;
    port.flush()?;
    let mut first = [0];
    port.read_exact(&mut first)?;
    if first[0] != b'O' {
        return decode_information(&first);
    }
    let mut reply = vec![b'O'; 14];
    port.read_exact(&mut reply[1..])?;
    decode_information(&reply)
}

/// `INFOn`, sent by the projector automatically (PDF p.56).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Standby,
    Warming,
    Cooling,
    OutOfRange,
    LampFail,
    FanLock,
    OverTemperature,
    LampHoursRunningOut,
    CoverOpen,
}

/// Decode `INFOn` (n 0–4 or 6–9; the table lists no 5).
pub fn decode_event(message: &[u8]) -> Result<Event> {
    use Event::*;
    Ok(match message {
        b"INFO0" => Standby,
        b"INFO1" => Warming,
        b"INFO2" => Cooling,
        b"INFO3" => OutOfRange,
        b"INFO4" => LampFail,
        b"INFO6" => FanLock,
        b"INFO7" => OverTemperature,
        b"INFO8" => LampHoursRunningOut,
        b"INFO9" => CoverOpen,
        _ => return Err(Error::InvalidReply),
    })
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
        // HEX column, PDF pp.55–56, with XX = 00.
        for (command, bytes) in [
            (PowerOn, "7E 30 30 30 30 20 31 0D"),
            (PowerOff, "7E 30 30 30 30 20 30 0D"),
            (Resync, "7E 30 30 30 31 20 31 0D"),
            (AvMute(true), "7E 30 30 30 32 20 31 0D"),
            (Mute(false), "7E 30 30 30 33 20 30 0D"),
            (Freeze(true), "7E 30 30 30 34 20 31 0D"),
            (PanRight, "7E 30 30 31 30 20 31 0D"),
            (Source(super::Source::Video), "7E 30 30 31 32 20 31 30 0D"),
            (Brightness(100), "7E 30 30 32 31 20 31 30 30 0D"),
            (Sharpness(31), "7E 30 30 32 33 20 33 31 0D"),
            (Format(super::Format::Native), "7E 30 30 36 30 20 36 0D"),
            (Zoom(-5), "7E 30 30 36 32 20 2D 35 0D"),
            (HImageShift(-50), "7E 30 30 36 33 20 2D 35 30 0D"),
            (VKeystone(40), "7E 30 30 36 36 20 34 30 0D"),
            (Language(20), "7E 30 30 37 30 20 32 30 0D"),
            (ProjectorId(0), "7E 30 30 37 39 20 30 30 0D"),
            (ProjectorId(99), "7E 30 30 37 39 20 39 39 0D"),
            (NextSource, "7E 30 30 31 30 30 20 33 0D"),
            (AutoPowerOff(1), "7E 30 30 31 30 36 20 31 0D"),
            (StandbyRgbOut(true), "7E 30 30 31 31 34 20 31 0D"),
            (BrightnessModeNormal(false), "7E 30 30 31 31 30 20 30 0D"),
            (Reset, "7E 30 30 31 31 32 20 31 0D"),
        ] {
            assert_eq!(command.encode(0).unwrap(), hex(bytes), "{command:?}");
        }
        assert_eq!(
            PowerOnWithPassword(9999).encode(0).unwrap(),
            hex("7E 30 30 30 30 20 31 20 7E 39 39 39 39 0D")
        );
        // The cc3 and cc4 rows repeat the cc1 and cc2 hex; the ASCII column
        // is sent.
        assert_eq!(ClosedCaptioning(3).encode(0).unwrap(), b"~0088 3\r");
        assert_eq!(PowerOn.encode(7).unwrap(), b"~0700 1\r");
        assert_eq!(
            encode_information(0).unwrap(),
            hex("7E 30 30 31 35 30 20 31 0D")
        );
        assert!(matches!(PowerOn.encode(100), Err(Error::InvalidId)));
        assert!(matches!(Zoom(26).encode(0), Err(Error::InvalidLevel)));
        assert!(matches!(Volume(21).encode(0), Err(Error::InvalidLevel)));
        assert!(matches!(
            PowerOnWithPassword(10000).encode(0),
            Err(Error::InvalidLevel)
        ));
    }

    #[test]
    fn replies() {
        assert!(Command::decode(b"P").is_ok());
        assert!(matches!(Command::decode(b"F"), Err(Error::NegativeAck)));
        assert!(matches!(Command::decode(b"OK"), Err(Error::InvalidReply)));
        assert_eq!(
            decode_information(b"OK1123405V1013").unwrap(),
            Information {
                power: true,
                lamp_hours: 1234,
                source: 5,
                firmware: "V101".into(),
                display_mode: 3
            }
        );
        assert!(matches!(decode_information(b"F"), Err(Error::NegativeAck)));
        assert!(decode_information(b"OK2123405V1013").is_err());
        assert!(decode_information(b"OK1123406V1013").is_err());
        assert_eq!(decode_event(b"INFO9").unwrap(), Event::CoverOpen);
        assert!(decode_event(b"INFO5").is_err());
    }

    #[test]
    fn execute_reads_returns() {
        struct Port(Vec<u8>, &'static [u8]);
        impl Read for Port {
            fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
                self.1.read(b)
            }
        }
        impl Write for Port {
            fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
                self.0.write(b)
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let mut port = Port(Vec::new(), b"PFOK0000000V1000F");
        PowerOn.execute(1, &mut port).unwrap();
        assert!(matches!(
            Mute(true).execute(1, &mut port),
            Err(Error::NegativeAck)
        ));
        assert!(!read_information(1, &mut port).unwrap().power);
        assert!(matches!(
            read_information(1, &mut port),
            Err(Error::NegativeAck)
        ));
        assert_eq!(port.0, b"~0100 1\r~0103 1\r~01150 1\r~01150 1\r");
    }
}
