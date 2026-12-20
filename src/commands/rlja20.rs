//! [LG RL-JA20 LCD projector owner’s manual, External control device setup](https://archive.org/download/manuallib-id-2698439/2698439.pdf).
//! Page numbers are the printed ones; a one-page mirror notice precedes the
//! manual, so the PDF page is one higher. This projector uses its own frame
//! instead of the two-letter protocol: `k`, a group digit and a function
//! character (`k00` for power), then the Set ID and data in hex, each after a
//! space, and CR (p.58). The acknowledgement starts with the group and
//! function characters only: `00 01 OK01x`. NG data 01 is an illegal code, 02
//! an unsupported function and 03 asks to wait (p.58). The manual specifies
//! 19200 baud, 8N1 and no flow control (p.57).
use crate::{Error, Result};
use std::io::{Read, Write};

/// Baud rate from the Communication Parameter Setup, p.57.
pub const BAUD: u32 = 19200;
/// Highest Set ID. The manual allows 1–99 (00–63 hex), and Set ID 0 controls
/// every connected projector (p.58). Broadcast is excluded because the
/// manual does not say which projector answers.
pub const MAX_ID: u8 = 99;

/// The 21 functions of the Command Reference List, p.58.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Function {
    /// `k00` 00 off, 01 on, p.59.
    Power,
    /// `k01` 00 A-RGB1, 01 A-RGB2, 02 D-RGB, 03 Video, 04 S-Video,
    /// 05 Component, p.59.
    Input,
    /// `k02` 00 16:9, 01 4:3, 02–05 Zoom 1–4, p.59.
    Aspect,
    /// `k03` 01 picture off, 00 picture on, p.59.
    ScreenMute,
    /// `k04` sub picture input, same values as [`Function::Input`], p.59.
    SubInput,
    /// `k30` 00–64, p.60.
    Contrast,
    /// `k31` 00–64, p.60.
    Brightness,
    /// `k32` 00–64, p.60.
    Color,
    /// `k33` 00 red to 64 green, step −50 to +50, p.60.
    Tint,
    /// `k34` 00–64, p.60.
    Sharpness,
    /// `k36` Color R adjustment 00–64, p.61.
    ColorR,
    /// `k37` Color G adjustment 00–64, p.61.
    ColorG,
    /// `k38` Color B adjustment 00–64, p.61.
    ColorB,
    /// `k39` Color temperature R 00–64, p.61.
    ColorTemperatureR,
    /// `k3a` Color temperature G 00–64, p.61.
    ColorTemperatureG,
    /// `k3b` Color temperature B 00–64, p.61.
    ColorTemperatureB,
    /// `k41` 00 full, 01 twin 1, 02 twin 2, p.62.
    TwinPicture,
    /// `k54` 00 mutes (volume off), 01 unmutes (volume on), p.62.
    AudioEnabled,
    /// `k50` 00–64, p.62.
    Volume,
    /// `k90` OSD lock: 00 off, 01 on (only the keypad power button works),
    /// p.62.
    OsdLock,
    /// `k91` remote control lock: 00 off, 01 on, p.62.
    RemoteLock,
}

impl Function {
    /// Every function, in the order of the Command Reference List (p.58).
    pub const ALL: [Self; 21] = [
        Self::Power,
        Self::Input,
        Self::Aspect,
        Self::ScreenMute,
        Self::SubInput,
        Self::Contrast,
        Self::Brightness,
        Self::Color,
        Self::Tint,
        Self::Sharpness,
        Self::ColorR,
        Self::ColorG,
        Self::ColorB,
        Self::ColorTemperatureR,
        Self::ColorTemperatureG,
        Self::ColorTemperatureB,
        Self::TwinPicture,
        Self::AudioEnabled,
        Self::Volume,
        Self::OsdLock,
        Self::RemoteLock,
    ];
    /// Command2-1 and Command2-2 (p.58).
    pub fn code(self) -> &'static str {
        match self {
            Self::Power => "00",
            Self::Input => "01",
            Self::Aspect => "02",
            Self::ScreenMute => "03",
            Self::SubInput => "04",
            Self::Contrast => "30",
            Self::Brightness => "31",
            Self::Color => "32",
            Self::Tint => "33",
            Self::Sharpness => "34",
            Self::ColorR => "36",
            Self::ColorG => "37",
            Self::ColorB => "38",
            Self::ColorTemperatureR => "39",
            Self::ColorTemperatureG => "3a",
            Self::ColorTemperatureB => "3b",
            Self::TwinPicture => "41",
            Self::AudioEnabled => "54",
            Self::Volume => "50",
            Self::OsdLock => "90",
            Self::RemoteLock => "91",
        }
    }
    /// Highest data value in the Data(Hexa) column, p.58.
    pub fn max(self) -> u8 {
        match self {
            Self::Power
            | Self::ScreenMute
            | Self::AudioEnabled
            | Self::OsdLock
            | Self::RemoteLock => 1,
            Self::TwinPicture => 2,
            Self::Input | Self::Aspect | Self::SubInput => 5,
            _ => 0x64,
        }
    }
    /// Encode a write: `k`, the function code, Set ID and data (p.58).
    pub fn write(self, id: u8, value: u8) -> Result<Vec<u8>> {
        if value > self.max() {
            return Err(Error::InvalidField("RL-JA20 data"));
        }
        self.frame(id, &format!("{value:02X}"))
    }
    /// Encode a status read, which sends data `FF` (pp.58–59).
    pub fn read(self, id: u8) -> Result<Vec<u8>> {
        self.frame(id, "FF")
    }
    fn frame(self, id: u8, data: &str) -> Result<Vec<u8>> {
        if !(1..=MAX_ID).contains(&id) {
            return Err(Error::InvalidId);
        }
        Ok(format!("k{} {id:02X} {data}\r", self.code()).into_bytes())
    }
    /// Decode `[Command2-1][Command2-2][ ][Set ID][ ][OK][Data][x]` and return
    /// the data byte (p.58). NG replies become [`Error::NegativeAck`].
    pub fn decode(self, id: u8, frame: &[u8]) -> Result<u8> {
        use Error::InvalidReply as Bad;
        if !(1..=MAX_ID).contains(&id) {
            return Err(Error::InvalidId);
        }
        let text = std::str::from_utf8(frame).map_err(|_| Bad)?;
        let body = text
            .strip_suffix('x')
            .and_then(|t| t.strip_prefix(self.code()))
            .and_then(|t| t.strip_prefix(' '))
            .ok_or(Bad)?;
        let (address, ack) = body.split_once(' ').ok_or(Bad)?;
        if u8::from_str_radix(address, 16).ok() != Some(id) || address.len() != 2 {
            return Err(Bad);
        }
        if ack.starts_with("NG") {
            return Err(Error::NegativeAck);
        }
        let data = ack.strip_prefix("OK").ok_or(Bad)?;
        if data.len() != 2 {
            return Err(Bad);
        }
        let value = u8::from_str_radix(data, 16).map_err(|_| Bad)?;
        if value > self.max() {
            return Err(Bad);
        }
        Ok(value)
    }
    /// Write a value and check that the acknowledgement returns it (p.58).
    pub fn set(self, port: &mut (impl Read + Write), id: u8, value: u8) -> Result<()> {
        let packet = self.write(id, value)?;
        if self.exchange(port, id, &packet)? == value {
            Ok(())
        } else {
            Err(Error::InvalidReply)
        }
    }
    /// Read the present status (p.59).
    pub fn get(self, port: &mut (impl Read + Write), id: u8) -> Result<u8> {
        let packet = self.read(id)?;
        self.exchange(port, id, &packet)
    }
    fn exchange(self, port: &mut (impl Read + Write), id: u8, packet: &[u8]) -> Result<u8> {
        port.write_all(packet)?;
        port.flush()?;
        let mut reply = Vec::new();
        let mut byte = [0];
        while reply.len() < 16 {
            port.read_exact(&mut byte)?;
            reply.push(byte[0]);
            if byte[0] == b'x' {
                return self.decode(id, &reply);
            }
        }
        Err(Error::InvalidReply)
    }
}

#[cfg(test)]
mod tests {
    use super::Function::*;
    use super::*;

    #[test]
    fn frames() {
        // Formats and data from the Command Reference List and pp.59–62.
        assert_eq!(Power.write(1, 1).unwrap(), b"k00 01 01\r");
        assert_eq!(Power.read(1).unwrap(), b"k00 01 FF\r");
        assert_eq!(ColorTemperatureG.write(99, 0x64).unwrap(), b"k3a 63 64\r");
        assert_eq!(Input.write(1, 5).unwrap(), b"k01 01 05\r");
        assert!(Input.write(1, 6).is_err());
        assert!(TwinPicture.write(1, 3).is_err());
        assert!(Volume.write(1, 0x65).is_err());
        assert!(Power.write(0, 1).is_err());
        assert!(Power.write(100, 1).is_err());
        assert_eq!(Power.decode(1, b"00 01 OK01x").unwrap(), 1);
        assert_eq!(
            ColorTemperatureB.decode(0x10, b"3b 10 OK64x").unwrap(),
            0x64
        );
        assert!(matches!(
            Power.decode(1, b"00 01 NG01x"),
            Err(Error::NegativeAck)
        ));
        assert!(Power.decode(1, b"01 01 OK01x").is_err());
        assert!(Power.decode(2, b"00 01 OK01x").is_err());
        assert!(Power.decode(1, b"00 01 OK02x").is_err());
        let codes: std::collections::HashSet<_> = Function::ALL.iter().map(|f| f.code()).collect();
        assert_eq!(codes.len(), 21);
    }

    #[test]
    fn exchange_reads_to_x() {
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
        let mut port = Port(Vec::new(), b"54 07 OK00x50 07 OK32x");
        AudioEnabled.set(&mut port, 7, 0).unwrap();
        assert_eq!(Volume.get(&mut port, 7).unwrap(), 0x32);
        assert_eq!(port.0, b"k54 07 00\rk50 07 FF\r");
    }
}
