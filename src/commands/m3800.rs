//! [LG M3800S/M2900S owner’s manual, Controlling the Multiple Product (viewer pages)](https://www.manualsdir.com/manuals/162890/lg-m3800s-m2900s.html?page=24).
//! These monitors use their own frame instead of the two-letter protocol:
//! `j`, the Set ID, one operation letter, three decimal digits and CR
//! (pp.25–26). The display answers only `OK` or `NG`, with no terminator and
//! no status data, so every operation is a write. The manual specifies 9600
//! baud, 8N1, no flow control and a straight cable (p.24).
use crate::{Error, Result};
use std::io::{Read, Write};

/// Baud rate from the Communication Parameter section, p.24.
pub const BAUD: u32 = 9600;
/// Highest Set ID. The manual gives 00–99, and 00 addresses every product.
/// Broadcast is excluded because every set would acknowledge (p.26).
pub const MAX_ID: u8 = 99;

/// Input source (l), p.27.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Rgb = 0,
    Dvi = 1,
}
/// Color temperature (p), p.29.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorTemperature {
    Normal = 0,
    Cool = 1,
    Warm = 2,
    User = 3,
}
/// Resolution (q), p.29.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution {
    W1366 = 0,
    W1360 = 1,
    W1024 = 2,
}
/// Zoom area (r), p.30.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zoom {
    Normal = 0,
    Zoom = 1,
    Full = 2,
}

/// The eight operations in the Command Reference List, p.25.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// Power (k), p.27.
    Power(bool),
    /// Source (l), p.27.
    Source(Source),
    /// Brightness (m) 0–100, p.28.
    Brightness(u8),
    /// Contrast (n) 0–100, p.28.
    Contrast(u8),
    /// Color temperature (p), p.29.
    ColorTemperature(ColorTemperature),
    /// Resolution (q), p.29.
    Resolution(Resolution),
    /// Zoom (r), p.30.
    Zoom(Zoom),
    /// Auto adjust (s), RGB only, p.30.
    AutoAdjust,
}

impl Command {
    fn parts(self) -> Result<(char, u8)> {
        Ok(match self {
            Self::Power(on) => ('k', on.into()),
            Self::Source(v) => ('l', v as u8),
            Self::Brightness(v) => ('m', level(v)?),
            Self::Contrast(v) => ('n', level(v)?),
            Self::ColorTemperature(v) => ('p', v as u8),
            Self::Resolution(v) => ('q', v as u8),
            Self::Zoom(v) => ('r', v as u8),
            Self::AutoAdjust => ('s', 0),
        })
    }
    /// Encode `[j][Set ID][Command2][Data][Cr]` (p.26). The manual gives the
    /// Set ID range as 00–99 without an example, so it is sent as two
    /// decimal digits.
    pub fn encode(self, id: u8) -> Result<Vec<u8>> {
        if !(1..=MAX_ID).contains(&id) {
            return Err(Error::InvalidId);
        }
        let (op, data) = self.parts()?;
        Ok(format!("j{id:02}{op}{data:03}\r").into_bytes())
    }
    /// Decode the two-byte acknowledgement (p.26).
    pub fn decode(reply: &[u8]) -> Result<()> {
        match reply {
            b"OK" => Ok(()),
            b"NG" => Err(Error::NegativeAck),
            _ => Err(Error::InvalidReply),
        }
    }
    /// Write the command and read exactly two acknowledgement bytes.
    pub fn execute(self, port: &mut (impl Read + Write), id: u8) -> Result<()> {
        let packet = self.encode(id)?;
        port.write_all(&packet)?;
        port.flush()?;
        let mut reply = [0; 2];
        port.read_exact(&mut reply)?;
        Self::decode(&reply)
    }
}

fn level(v: u8) -> Result<u8> {
    if v > 100 {
        return Err(Error::InvalidLevel);
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Command::*;

    #[test]
    fn frames() {
        // Data values from the protocol pages, pp.27–30.
        for (command, frame) in [
            (Power(true), "j01k001\r"),
            (Power(false), "j01k000\r"),
            (Source(super::Source::Dvi), "j01l001\r"),
            (Brightness(100), "j01m100\r"),
            (Contrast(0), "j01n000\r"),
            (ColorTemperature(super::ColorTemperature::User), "j01p003\r"),
            (Resolution(super::Resolution::W1024), "j01q002\r"),
            (Zoom(super::Zoom::Full), "j01r002\r"),
            (AutoAdjust, "j01s000\r"),
        ] {
            assert_eq!(command.encode(1).unwrap(), frame.as_bytes());
        }
        assert_eq!(Power(true).encode(99).unwrap(), b"j99k001\r");
        assert!(Power(true).encode(0).is_err());
        assert!(Power(true).encode(100).is_err());
        assert!(Brightness(101).encode(1).is_err());
        assert!(Command::decode(b"OK").is_ok());
        assert!(matches!(Command::decode(b"NG"), Err(Error::NegativeAck)));
        assert!(matches!(Command::decode(b"ok"), Err(Error::InvalidReply)));
    }

    #[test]
    fn execute_reads_two_bytes() {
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
        let mut port = Port(Vec::new(), b"OKNG");
        Contrast(50).execute(&mut port, 7).unwrap();
        assert_eq!(port.0, b"j07n050\r");
        assert_eq!(port.1, b"NG");
        assert!(matches!(
            AutoAdjust.execute(&mut port, 7),
            Err(Error::NegativeAck)
        ));
    }
}
