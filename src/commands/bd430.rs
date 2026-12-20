//! [LG BD430/BD450/BD460 projector owner’s manual P/N 4100411501 Rev. B, RS232 Control Method (manualsdir viewer pages)](https://www.manualsdir.com/manuals/387231/lg-bd430-bd460-bd450.html?page=65).
//! These projectors use their own text protocol instead of the two-letter
//! frame: a case-sensitive command such as `A00` or `AW SCREEN WIDE` followed
//! by CR, with no Set ID (p.66). `A` commands answer `-` CR, `AW` commands
//! answer `000` CR, and both answer `?` CR when rejected. The manual specifies
//! 19200 baud, 8N1, no flow control and a cross cable (p.65). It applies to
//! BD430, BD450 and BD460, and the declaration of conformity (p.73) also names
//! BD470. Full and Natural wide are marked “For BD460 only” (p.66).
use crate::{Error, Result};
use std::io::{Read, Write};

/// Baud rate from the Port Setting table, p.65.
pub const BAUD: u32 = 19200;

/// Sent within one second, this temporarily cancels the one-second command
/// timeout (p.66). The manual documents no reply to it.
pub const CANCEL_TIMEOUT: &[u8] = b"#!\r";

/// The 44 operations of section 2 that return only OK or NG, pp.66–72.
/// Input mode read (`AR1`) is [`read_input`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// 2.1 `A00`, power on from standby, p.66.
    PowerOn,
    /// 2.2 `A01`, power off immediately, p.66.
    PowerOffNow,
    /// 2.3 `A02`, shows “Power off?” like the POWER key, p.66.
    PowerOff,
    /// 2.4 `A05`, input RGB1, p.67.
    Rgb1,
    /// 2.5 `A06`, input RGB2, p.67.
    Rgb2,
    /// 2.6 `A07`, input Component, p.67.
    Component,
    /// 2.7 `A33`, input Video, p.67.
    Video,
    /// 2.8 `A34`, input S-Video, p.67.
    SVideo,
    /// 2.9 `A36`, input HDMI, p.67.
    Hdmi,
    /// 2.10 `AW TERMINAL COMPUTER`, RGB 2 as input, p.67.
    Rgb2Input,
    /// 2.11 `AW TERMINAL MONITOR`, RGB 2 as output, p.67.
    Rgb2Output,
    /// 2.12 `A8E`, keystone up, p.68.
    KeystoneUp,
    /// 2.13 `A8F`, keystone down, p.68.
    KeystoneDown,
    /// 2.14 `A1C`, open the on-screen menu, p.68.
    MenuOn,
    /// 2.15 `A1D`, close the on-screen menu, p.68.
    MenuOff,
    /// 2.17 `AW AUTOSETUP START`, p.68.
    AutoSetup,
    /// 2.18 `A43`, still on, p.68.
    StillOn,
    /// 2.19 `A44`, still off, p.69.
    StillOff,
    /// 2.20 `A0D`, blank (video mute) on, p.69.
    BlankOn,
    /// 2.21 `A0E`, blank off, p.69.
    BlankOff,
    /// 2.22 `A8A`, timer cycles start, stop and off, p.69.
    Timer,
    /// 2.23 `A0B`, mute on, p.69.
    MuteOn,
    /// 2.24 `A0C`, mute off, p.69.
    MuteOff,
    /// 2.25 `AW LAMPMODE NORMAL`, p.69.
    LampNormal,
    /// 2.26 `AW LAMPMODE ECO`, p.70.
    LampEco,
    /// 2.27 `A30`, digital zoom +, p.70.
    ZoomIn,
    /// 2.28 `A31`, digital zoom −, p.70.
    ZoomOut,
    /// 2.29 `A09`, volume +, p.70.
    VolumeUp,
    /// 2.30 `A0A`, volume −, p.70.
    VolumeDown,
    /// 2.31 `AW SCREEN WIDE`, 16:9, p.70.
    Wide,
    /// 2.32 `AW SCREEN FULL`, 4:3, p.70.
    FourThree,
    /// 2.33 `AW SCREEN NORMAL`, p.71.
    Normal,
    /// 2.34 `AW SCREEN CUSTOM`, p.71.
    Custom,
    /// 2.35 `A19`, image select Dynamic, p.71.
    Dynamic,
    /// 2.36 `A11`, image select Standard, p.71.
    Standard,
    /// 2.37 `A12`, image select Cinema, p.71.
    Cinema,
    /// 2.38 `A39`, image select Colorboard, p.71.
    Colorboard,
    /// 2.39 `A3A`, navigation right, p.71.
    Right,
    /// 2.40 `A3B`, navigation left. Only in the list on p.66, which has no
    /// detail table for it.
    Left,
    /// 2.41 `A3C`, navigation up, p.72.
    Up,
    /// 2.42 `A3D`, navigation down, p.72.
    Down,
    /// 2.43 `A3F`, select, p.72.
    Select,
    /// 2.44 `AW SCREEN 1610FULL`, BD460 only, p.72.
    Full,
    /// 2.45 `AW SCREEN NATURAL WIDE`, BD460 only, p.72.
    NaturalWide,
}

impl Command {
    /// Command text without the CR, as quoted in the tables on pp.66–72.
    pub fn text(self) -> &'static str {
        use Command::*;
        match self {
            PowerOn => "A00",
            PowerOffNow => "A01",
            PowerOff => "A02",
            Rgb1 => "A05",
            Rgb2 => "A06",
            Component => "A07",
            Video => "A33",
            SVideo => "A34",
            Hdmi => "A36",
            Rgb2Input => "AW TERMINAL COMPUTER",
            Rgb2Output => "AW TERMINAL MONITOR",
            KeystoneUp => "A8E",
            KeystoneDown => "A8F",
            MenuOn => "A1C",
            MenuOff => "A1D",
            AutoSetup => "AW AUTOSETUP START",
            StillOn => "A43",
            StillOff => "A44",
            BlankOn => "A0D",
            BlankOff => "A0E",
            Timer => "A8A",
            MuteOn => "A0B",
            MuteOff => "A0C",
            LampNormal => "AW LAMPMODE NORMAL",
            LampEco => "AW LAMPMODE ECO",
            ZoomIn => "A30",
            ZoomOut => "A31",
            VolumeUp => "A09",
            VolumeDown => "A0A",
            Wide => "AW SCREEN WIDE",
            FourThree => "AW SCREEN FULL",
            Normal => "AW SCREEN NORMAL",
            Custom => "AW SCREEN CUSTOM",
            Dynamic => "A19",
            Standard => "A11",
            Cinema => "A12",
            Colorboard => "A39",
            Right => "A3A",
            Left => "A3B",
            Up => "A3C",
            Down => "A3D",
            Select => "A3F",
            Full => "AW SCREEN 1610FULL",
            NaturalWide => "AW SCREEN NATURAL WIDE",
        }
    }
    /// Encode the command text and CR (p.66).
    pub fn encode(self) -> Vec<u8> {
        format!("{}\r", self.text()).into_bytes()
    }
    /// Decode the reply: `-` CR for `A` commands, `000` CR for `AW`
    /// commands and `?` CR for NG (pp.66–72).
    pub fn decode(self, reply: &[u8]) -> Result<()> {
        let ok: &[u8] = if self.text().starts_with("AW ") {
            b"000\r"
        } else {
            b"-\r"
        };
        if reply == ok {
            Ok(())
        } else if reply == b"?\r" {
            Err(Error::NegativeAck)
        } else {
            Err(Error::InvalidReply)
        }
    }
    /// Write the command and read one CR-terminated reply.
    pub fn execute(self, port: &mut (impl Read + Write)) -> Result<()> {
        port.write_all(&self.encode())?;
        port.flush()?;
        self.decode(&line(port)?)
    }
}

/// Input mode returned by `AR1`, p.68.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Hdmi = 1,
    Rgb1 = 2,
    Rgb2 = 3,
    Component = 4,
    SVideo = 5,
    Video = 6,
}

/// 2.16 Input mode read, `AR1` CR, p.68.
pub const READ_INPUT: &[u8] = b"AR1\r";

/// Decode the `AR1` reply, one digit 1–6 and CR, or `?` CR (p.68).
pub fn decode_input(reply: &[u8]) -> Result<Input> {
    Ok(match reply {
        b"1\r" => Input::Hdmi,
        b"2\r" => Input::Rgb1,
        b"3\r" => Input::Rgb2,
        b"4\r" => Input::Component,
        b"5\r" => Input::SVideo,
        b"6\r" => Input::Video,
        b"?\r" => return Err(Error::NegativeAck),
        _ => return Err(Error::InvalidReply),
    })
}

/// Send `AR1` and decode the current input (p.68).
pub fn read_input(port: &mut (impl Read + Write)) -> Result<Input> {
    port.write_all(READ_INPUT)?;
    port.flush()?;
    decode_input(&line(port)?)
}

/// Read up to and including CR. The longest documented reply is four bytes.
fn line(port: &mut impl Read) -> Result<Vec<u8>> {
    let mut reply = Vec::new();
    while reply.len() < 4 {
        let mut b = [0];
        port.read_exact(&mut b)?;
        reply.push(b[0]);
        if b[0] == b'\r' {
            return Ok(reply);
        }
    }
    Err(Error::InvalidReply)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Command::*;

    #[test]
    fn frames() {
        // Hex dumps printed in the detail tables, pp.66–72.
        for (command, hex) in [
            (PowerOn, "41 30 30 0d"),
            (PowerOffNow, "41 30 31 0d"),
            (PowerOff, "41 30 32 0d"),
            (Rgb1, "41 30 35 0d"),
            (Rgb2, "41 30 36 0d"),
            (Component, "41 30 37 0d"),
            (Video, "41 33 33 0d"),
            (SVideo, "41 33 34 0d"),
            (Hdmi, "41 33 36 0d"),
            (
                Rgb2Input,
                "41 57 20 54 45 52 4D 49 4E 41 4C 20 43 4F 4D 50 55 54 45 52 0d",
            ),
            (
                Rgb2Output,
                "41 57 20 54 45 52 4D 49 4E 41 4C 20 4D 4F 4E 49 54 4F 52 0d",
            ),
            (KeystoneUp, "41 38 45 0d"),
            (KeystoneDown, "41 38 46 0d"),
            (MenuOn, "41 31 43 0d"),
            (MenuOff, "41 31 44 0d"),
            (
                AutoSetup,
                "41 57 20 41 55 54 4F 53 45 54 55 50 20 53 54 41 52 54 0d",
            ),
            (StillOn, "41 34 33 0d"),
            (StillOff, "41 34 34 0d"),
            (BlankOn, "41 30 44 0d"),
            (BlankOff, "41 30 45 0d"),
            (Timer, "41 38 41 0d"),
            (MuteOn, "41 30 42 0d"),
            (MuteOff, "41 30 43 0d"),
            (
                LampNormal,
                "41 57 20 4C 41 4D 50 4D 4F 44 45 20 4E 4F 52 4D 41 4C 0d",
            ),
            (LampEco, "41 57 20 4C 41 4D 50 4D 4F 44 45 20 45 43 4F 0d"),
            (ZoomIn, "41 33 30 0d"),
            (ZoomOut, "41 33 31 0d"),
            (VolumeUp, "41 30 39 0d"),
            (VolumeDown, "41 30 41 0d"),
            (Wide, "41 57 20 53 43 52 45 45 4E 20 57 49 44 45 0d"),
            (FourThree, "41 57 20 53 43 52 45 45 4E 20 46 55 4C 4C 0d"),
            (Custom, "41 57 20 53 43 52 45 45 4E 20 43 55 53 54 4F 4D 0d"),
            (Dynamic, "41 31 39 0d"),
            (Standard, "41 31 31 0d"),
            (Cinema, "41 31 32 0d"),
            (Colorboard, "41 33 39 0d"),
            (Right, "41 33 41 0d"),
            (Up, "41 33 43 0d"),
            (Down, "41 33 44 0d"),
            (Select, "41 33 46 0d"),
            (
                NaturalWide,
                "41 57 20 53 43 52 45 45 4E 20 4E 41 54 55 52 41 4C 20 57 49 44 45 0d",
            ),
        ] {
            let bytes: Vec<u8> = hex
                .split(' ')
                .map(|b| u8::from_str_radix(b, 16).unwrap())
                .collect();
            assert_eq!(command.encode(), bytes, "{command:?}");
        }
        // Quoted text only: the p.71 and p.72 hex dumps disagree with it, and
        // A3B appears only in the p.66 list.
        assert_eq!(Normal.encode(), b"AW SCREEN NORMAL\r");
        assert_eq!(Full.encode(), b"AW SCREEN 1610FULL\r");
        assert_eq!(Left.encode(), b"A3B\r");
        assert_eq!(READ_INPUT, [0x41, 0x52, 0x31, 0x0d]);
    }

    #[test]
    fn replies() {
        assert!(PowerOn.decode(b"-\r").is_ok());
        assert!(matches!(PowerOn.decode(b"000\r"), Err(Error::InvalidReply)));
        assert!(Wide.decode(b"000\r").is_ok());
        assert!(matches!(Wide.decode(b"-\r"), Err(Error::InvalidReply)));
        assert!(matches!(Wide.decode(b"?\r"), Err(Error::NegativeAck)));
        assert!(matches!(MuteOn.decode(b"?\r"), Err(Error::NegativeAck)));
        for (reply, input) in [
            (b"1\r", Input::Hdmi),
            (b"2\r", Input::Rgb1),
            (b"3\r", Input::Rgb2),
            (b"4\r", Input::Component),
            (b"5\r", Input::SVideo),
            (b"6\r", Input::Video),
        ] {
            assert_eq!(decode_input(reply).unwrap(), input);
        }
        assert!(matches!(decode_input(b"7\r"), Err(Error::InvalidReply)));
        assert!(matches!(decode_input(b"?\r"), Err(Error::NegativeAck)));
    }

    #[test]
    fn execute_reads_to_cr() {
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
        let mut port = Port(Vec::new(), b"000\r-\r4\r?\r");
        LampEco.execute(&mut port).unwrap();
        BlankOn.execute(&mut port).unwrap();
        assert_eq!(read_input(&mut port).unwrap(), Input::Component);
        assert!(matches!(
            PowerOff.execute(&mut port),
            Err(Error::NegativeAck)
        ));
        assert_eq!(port.0, b"AW LAMPMODE ECO\rA0D\rAR1\rA02\r");
        let mut long = Port(Vec::new(), b"00000\r");
        assert!(matches!(Wide.execute(&mut long), Err(Error::InvalidReply)));
    }
}
