#![doc = include_str!("../README.md")]
use std::io::{self, Read, Write};

/// A duplex byte stream. Implementations should enforce finite I/O timeouts.
pub trait Transport: Read + Write {}
impl<T: Read + Write> Transport for T {}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[cfg(feature = "serial")]
    #[error(transparent)]
    Serial(#[from] serialport::Error),
    #[error("Set ID must be 1..=99")]
    InvalidId,
    #[error("expected a level from 0 to 100")]
    InvalidLevel,
    #[error("display rejected command with code {0:02X}")]
    Rejected(u8),
    #[error("invalid or mismatched LG acknowledgement")]
    InvalidReply,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerState {
    Off,
    On,
}

/// Input codes for the xb command. Other codes depend on the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Input(pub u8);
impl Input {
    pub const HDMI1: Self = Self(0x90);
    pub const HDMI2: Self = Self(0x91);
    pub const HDMI3: Self = Self(0x92);
    pub const HDMI4: Self = Self(0x93);
}

/// One addressed LG display. Commands wait for a matching acknowledgement.
pub struct Monitor<T> {
    transport: T,
    id: u8,
}

#[cfg(feature = "serial")]
impl Monitor<Box<dyn serialport::SerialPort>> {
    /// Open a crossed 9600 baud 8N1 connection without flow control.
    pub fn open(path: &str, timeout: std::time::Duration, id: u8) -> Result<Self> {
        let port = serialport::new(path, 9600)
            .data_bits(serialport::DataBits::Eight)
            .parity(serialport::Parity::None)
            .stop_bits(serialport::StopBits::One)
            .flow_control(serialport::FlowControl::None)
            .timeout(timeout)
            .open()?;
        Self::new(port, id)
    }
}

impl<T: Transport> Monitor<T> {
    /// Pass a decimal Set ID. Broadcast cannot guarantee a single reply.
    pub fn new(transport: T, id: u8) -> Result<Self> {
        if !(1..=99).contains(&id) {
            return Err(Error::InvalidId);
        }
        Ok(Self { transport, id })
    }

    pub fn into_inner(self) -> T {
        self.transport
    }

    fn exchange(&mut self, cmd: &str, data: u8) -> Result<u8> {
        let request = format!("{cmd} {:02X} {data:02X}\r", self.id);
        self.transport.write_all(request.as_bytes())?;
        self.transport.flush()?;
        // Read only through the terminator, even on a short or malformed frame.
        let mut frame = [0; 10];
        for byte in &mut frame {
            self.transport.read_exact(std::slice::from_mut(byte))?;
            if *byte == b'x' {
                break;
            }
        }
        if frame[0] != cmd.as_bytes()[1]
            || frame[1] != b' '
            || hex(&frame[2..4])? != self.id
            || frame[4] != b' '
            || frame[9] != b'x'
        {
            return Err(Error::InvalidReply);
        }
        let value = hex(&frame[7..9])?;
        match &frame[5..7] {
            b"NG" => Err(Error::Rejected(value)),
            b"OK" if data == 0xff || data == value => Ok(value),
            _ => Err(Error::InvalidReply),
        }
    }

    pub fn power_status_read(&mut self) -> Result<PowerState> {
        match self.exchange("ka", 0xff)? {
            0 => Ok(PowerState::Off),
            1 => Ok(PowerState::On),
            _ => Err(Error::InvalidReply),
        }
    }
    pub fn set_power(&mut self, state: PowerState) -> Result<()> {
        self.exchange("ka", u8::from(state == PowerState::On))
            .map(drop)
    }
    pub fn input(&mut self) -> Result<Input> {
        match self.exchange("xb", 0xff)? {
            0xff => Err(Error::InvalidReply),
            v => Ok(Input(v)),
        }
    }
    pub fn set_input(&mut self, input: Input) -> Result<()> {
        if input.0 == 0xff {
            return Err(
                io::Error::new(io::ErrorKind::InvalidInput, "FF is reserved for queries").into(),
            );
        }
        self.exchange("xb", input.0).map(drop)
    }
    pub fn volume(&mut self) -> Result<u8> {
        match self.exchange("kf", 0xff)? {
            v @ 0..=100 => Ok(v),
            _ => Err(Error::InvalidReply),
        }
    }
    pub fn set_volume(&mut self, level: u8) -> Result<()> {
        if level > 100 {
            return Err(Error::InvalidLevel);
        }
        self.exchange("kf", level).map(drop)
    }
    pub fn screen_muted(&mut self) -> Result<bool> {
        match self.exchange("kd", 0xff)? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(Error::InvalidReply),
        }
    }
    pub fn set_screen_muted(&mut self, muted: bool) -> Result<()> {
        self.exchange("kd", muted.into()).map(drop)
    }
}

fn hex(bytes: &[u8]) -> Result<u8> {
    if !bytes.iter().all(u8::is_ascii_hexdigit) {
        return Err(Error::InvalidReply);
    }
    std::str::from_utf8(bytes)
        .ok()
        .and_then(|s| u8::from_str_radix(s, 16).ok())
        .ok_or(Error::InvalidReply)
}
