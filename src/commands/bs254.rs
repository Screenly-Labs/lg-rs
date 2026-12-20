//! [BS254/BX254/BX324 DLP projector user’s manual (Projector Central PDF)](https://www.projectorcentral.com/pdf/projector_manual_5653.pdf).
//! RS232C Setting, PDF pp.52–56 (printed pp.46–50). The specification table
//! (PDF p.48) names BS254, BX254 and BX324. Projector Central serves the same
//! file for its BS275, BX275, BX254 and BX324 pages; the manual itself does
//! not name BS275 or BX275, so they are not mapped here.
//!
//! LG hosts the [BS274/BX274/BX324 manual](https://gscs-b2c.lge.com/open/downloadFile?fileId=KROWM000336570.pdf)
//! (also `fileId=KROWM000285490.pdf`, byte-identical), whose RS232C Setting
//! section on PDF pp.53–57 (printed pp.47–51) repeats this one without the
//! S-Video input command `~SS` and without S-Video in the Color/Tint sources
//! and the input query response. [`Operation::InputSVideo`] is therefore
//! documented for BS254/BX254 only.
//!
//! These projectors use their own text protocol with no Set ID: `~`, a
//! command code, optional ASCII data and CR, for example `~sB100` CR to set
//! brightness 100 (PDF pp.53–55). The manual specifies 9600 bps, 8 data bits,
//! no parity, 1 stop bit, no flow control and at least 1 ms before the next
//! command (p.52). It says the projector “may send a return code” but does
//! not define one for operation, remote or set commands (p.53), so those are
//! encode-only. Query responses are plain text (p.56) with no documented
//! terminator; [`Query::decode`] takes the text without framing.
//! “Data range may be different for different models” (p.55).
use crate::{Error, Result};

/// Baud rate, PDF p.52.
pub const BAUD: u32 = 9600;

fn frame(body: String) -> Vec<u8> {
    format!("~{body}\r").into_bytes()
}

/// Operation commands, PDF p.53.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    /// `~PN`, works only in standby.
    PowerOn,
    /// `~PF`.
    PowerOff,
    /// `~AI`.
    AutoImage,
    /// `~RL`.
    LampHourReset,
    /// `~SR`.
    InputRgb,
    /// `~SV`.
    InputVideo,
    /// `~SS`, BS254/BX254 manual only.
    InputSVideo,
}

impl Operation {
    /// Encode the command and CR.
    pub fn encode(self) -> Vec<u8> {
        use Operation::*;
        frame(
            match self {
                PowerOn => "PN",
                PowerOff => "PF",
                AutoImage => "AI",
                LampHourReset => "RL",
                InputRgb => "SR",
                InputVideo => "SV",
                InputSVideo => "SS",
            }
            .into(),
        )
    }
}

/// Remote commands simulating the IR handset, `~r` and a letter, PDF p.54.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Remote {
    Up,
    Down,
    Left,
    Right,
    Power,
    Input,
    Auto,
    KeystonePlus,
    KeystoneMinus,
    Menu,
    Status,
    Mute,
    ZoomPlus,
    ZoomMinus,
    Blank,
    Freeze,
    VolumePlus,
    VolumeMinus,
    Enter,
}

impl Remote {
    /// Encode `~r`, the key letter and CR.
    pub fn encode(self) -> Vec<u8> {
        use Remote::*;
        let key = match self {
            Up => 'U',
            Down => 'D',
            Left => 'L',
            Right => 'R',
            Power => 'P',
            Input => 'I',
            Auto => 'A',
            KeystonePlus => 'K',
            KeystoneMinus => 'J',
            Menu => 'M',
            Status => 'S',
            Mute => 'T',
            ZoomPlus => 'Z',
            ZoomMinus => 'Y',
            Blank => 'B',
            Freeze => 'F',
            VolumePlus => 'V',
            VolumeMinus => 'W',
            Enter => 'N',
        };
        frame(format!("r{key}"))
    }
}

/// Set value commands, `~s`, a letter and ASCII data (PDF pp.54–55).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Set {
    /// `~sB`, 0–100.
    Brightness(u8),
    /// `~sC`, 0–100.
    Contrast(u8),
    /// `~sR`, 0–100 (Video/S-Video/Component).
    Color(u8),
    /// `~sN`, 0–100 (Video/S-Video/Component).
    Tint(u8),
    /// `~sA`, 0 Fill, 1 4:3, 2 16:9, 3 Letter Box, 4 Native.
    Scaling(u8),
    /// `~sT`, 0 Cold, 1 Normal, 2 Warm.
    ColorTemperature(u8),
    /// `~sJ`, 0 Front, 1 Rear, 2 Rear+Ceiling, 3 Ceiling.
    ProjectionMode(u8),
}

impl Set {
    /// Encode `~s`, the item letter, the decimal data and CR.
    pub fn encode(self) -> Result<Vec<u8>> {
        use Set::*;
        let (item, value, max) = match self {
            Brightness(v) => ('B', v, 100),
            Contrast(v) => ('C', v, 100),
            Color(v) => ('R', v, 100),
            Tint(v) => ('N', v, 100),
            Scaling(v) => ('A', v, 4),
            ColorTemperature(v) => ('T', v, 2),
            ProjectionMode(v) => ('J', v, 3),
        };
        if value > max {
            return Err(Error::InvalidLevel);
        }
        Ok(frame(format!("s{item}{value}")))
    }
}

/// Query commands, `~q` and a letter (PDF p.55).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Query {
    PowerState,
    InputSelect,
    LampHours,
    Brightness,
    Contrast,
    Color,
    Tint,
    Scaling,
    ColorTemperature,
    ProjectionMode,
}

/// A decoded query response (PDF p.56).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Response {
    /// `On` or `Off`.
    Power(bool),
    /// `RGB`, `Video`, `S-Video` or `Component`.
    Input(&'static str),
    /// Lamp hours or a 0–100 level.
    Number(u16),
    /// `Fill`, `4:3`, `16:9`, `LetterBox` or `Native`.
    Scaling(&'static str),
    /// `Cold`, `Normal` or `Warm`.
    ColorTemperature(&'static str),
    /// `Front`, `Rear+Ceiling`, `Rear` or `Ceiling`.
    ProjectionMode(&'static str),
}

fn pick(text: &str, options: &[&'static str]) -> Result<&'static str> {
    options
        .iter()
        .find(|o| **o == text)
        .copied()
        .ok_or(Error::InvalidReply)
}

impl Query {
    fn letter(self) -> char {
        use Query::*;
        match self {
            PowerState => 'P',
            InputSelect => 'S',
            LampHours => 'L',
            Brightness => 'B',
            Contrast => 'C',
            Color => 'R',
            Tint => 'N',
            Scaling => 'A',
            ColorTemperature => 'T',
            ProjectionMode => 'J',
        }
    }
    /// Encode `~q`, the item letter and CR.
    pub fn encode(self) -> Vec<u8> {
        frame(format!("q{}", self.letter()))
    }
    /// Decode the response text, without any framing.
    pub fn decode(self, text: &str) -> Result<Response> {
        use Query::*;
        Ok(match self {
            PowerState => Response::Power(match text {
                "On" => true,
                "Off" => false,
                _ => return Err(Error::InvalidReply),
            }),
            InputSelect => Response::Input(pick(text, &["RGB", "Video", "S-Video", "Component"])?),
            Scaling => {
                Response::Scaling(pick(text, &["Fill", "4:3", "16:9", "LetterBox", "Native"])?)
            }
            ColorTemperature => {
                Response::ColorTemperature(pick(text, &["Cold", "Normal", "Warm"])?)
            }
            ProjectionMode => {
                Response::ProjectionMode(pick(text, &["Front", "Rear+Ceiling", "Rear", "Ceiling"])?)
            }
            LampHours | Brightness | Contrast | Color | Tint => {
                if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(Error::InvalidReply);
                }
                let n: u16 = text.parse().map_err(|_| Error::InvalidReply)?;
                if self != LampHours && n > 100 {
                    return Err(Error::InvalidReply);
                }
                Response::Number(n)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames() {
        assert_eq!(Operation::PowerOn.encode(), b"~PN\r");
        assert_eq!(Operation::InputSVideo.encode(), b"~SS\r");
        assert_eq!(Remote::KeystoneMinus.encode(), b"~rJ\r");
        assert_eq!(Remote::Enter.encode(), b"~rN\r");
        // Examples on PDF p.55 and p.56.
        assert_eq!(Set::Brightness(100).encode().unwrap(), b"~sB100\r");
        assert_eq!(Set::ColorTemperature(2).encode().unwrap(), b"~sT2\r");
        assert_eq!(Query::Brightness.encode(), b"~qB\r");
        assert_eq!(Query::ColorTemperature.encode(), b"~qT\r");
        assert!(matches!(Set::Scaling(5).encode(), Err(Error::InvalidLevel)));
        assert!(matches!(
            Set::Contrast(101).encode(),
            Err(Error::InvalidLevel)
        ));
    }

    #[test]
    fn responses() {
        // Examples on PDF p.56.
        assert_eq!(
            Query::Brightness.decode("100").unwrap(),
            Response::Number(100)
        );
        assert_eq!(
            Query::ColorTemperature.decode("Warm").unwrap(),
            Response::ColorTemperature("Warm")
        );
        assert_eq!(
            Query::LampHours.decode("2000").unwrap(),
            Response::Number(2000)
        );
        assert_eq!(
            Query::PowerState.decode("Off").unwrap(),
            Response::Power(false)
        );
        assert_eq!(
            Query::InputSelect.decode("Component").unwrap(),
            Response::Input("Component")
        );
        assert_eq!(
            Query::ProjectionMode.decode("Rear+Ceiling").unwrap(),
            Response::ProjectionMode("Rear+Ceiling")
        );
        assert!(Query::Brightness.decode("101").is_err());
        assert!(Query::Scaling.decode("Wide").is_err());
        assert!(Query::PowerState.decode("on").is_err());
    }
}
