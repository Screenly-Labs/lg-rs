#![doc = include_str!("../README.md")]
pub mod commands;
pub mod management;
pub mod network;
pub mod platform;
pub mod protocol;
pub mod udap;
pub mod wol;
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
    #[error("Set ID outside the addressed range for this protocol")]
    InvalidId,
    #[error("level outside the range for this command")]
    InvalidLevel,
    #[error("display rejected command with code {0:02X}")]
    Rejected(u8),
    #[error("invalid or mismatched LG acknowledgement")]
    InvalidReply,
    #[error("invalid field {0}")]
    InvalidField(&'static str),
    #[error("display does not support this function")]
    Unsupported,
    #[error("display rejected the command without a reason")]
    NegativeAck,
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
    id: u16,
}

#[cfg(feature = "serial")]
impl Monitor<Box<dyn serialport::SerialPort>> {
    /// Open a crossed 9600 baud 8N1 connection without flow control.
    pub fn open(path: &str, timeout: std::time::Duration, id: u8) -> Result<Self> {
        if !(1..=99).contains(&id) {
            return Err(Error::InvalidId);
        }
        Self::open_at(path, timeout, id.into(), 9600)
    }
    /// Open a serial connection at the documented speed for a request.
    /// This does not send the request.
    pub fn open_for<R>(
        path: &str,
        timeout: std::time::Duration,
        id: u16,
        request: &protocol::Request<R>,
    ) -> Result<Self> {
        request.encode(id)?;
        Self::open_at(path, timeout, id, request.baud())
    }
    fn open_at(path: &str, timeout: std::time::Duration, id: u16, baud: u32) -> Result<Self> {
        let port = serialport::new(path, baud)
            .data_bits(serialport::DataBits::Eight)
            .parity(serialport::Parity::None)
            .stop_bits(serialport::StopBits::One)
            .flow_control(serialport::FlowControl::None)
            .timeout(timeout)
            .open()?;
        Self::addressed(port, id)
    }
}

impl Monitor<std::net::TcpStream> {
    /// Connect to the Set-ID command service of a networked signage display,
    /// for example `(ip, lg_rs::platform::CONTROL_PORT)`.
    /// The service takes the same frames as RS-232C, so every profile in
    /// [`commands`] works over it. Pass the Set ID shown in the display's
    /// General menu, 1 to 1000. Each connection attempt and each socket
    /// read or write is bounded by `timeout`, so a reply that trickles in
    /// can take longer than `timeout` in total. After a timeout or framing
    /// error, drop the connection and reconnect before retrying. A late
    /// acknowledgement would otherwise be read as the reply to the next
    /// request. A display in PM Mode “Network Ready” (webOS Signage 4.0
    /// and later) still accepts power on while off and takes several seconds
    /// to start. Older displays need Wake-on-LAN instead, see [`wol`].
    pub fn connect(
        addr: impl std::net::ToSocketAddrs,
        timeout: std::time::Duration,
        id: u16,
    ) -> Result<Self> {
        if !(1..=1000).contains(&id) {
            return Err(Error::InvalidId);
        }
        let mut last = None;
        for a in addr.to_socket_addrs()? {
            match std::net::TcpStream::connect_timeout(&a, timeout) {
                Ok(stream) => {
                    stream.set_read_timeout(Some(timeout))?;
                    stream.set_write_timeout(Some(timeout))?;
                    stream.set_nodelay(true)?;
                    return Self::addressed(stream, id);
                }
                Err(e) => last = Some(e),
            }
        }
        Err(last
            .unwrap_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no address"))
            .into())
    }
}

impl<T: Transport> Monitor<T> {
    /// Pass a decimal Set ID. Broadcast cannot guarantee a single reply.
    pub fn new(transport: T, id: u8) -> Result<Self> {
        if !(1..=99).contains(&id) {
            return Err(Error::InvalidId);
        }
        Self::addressed(transport, id.into())
    }

    pub fn into_inner(self) -> T {
        self.transport
    }

    fn exchange(&mut self, cmd: &'static str, data: u8) -> Result<u8> {
        let reply = self.execute(protocol::single(cmd, data))?;
        if data != 255 && reply != data {
            return Err(Error::InvalidReply);
        }
        Ok(reply)
    }

    /// Read power (ka). LG LK59/LK61/LK62 MFL70380002, External Control Device Setup §§1–5 and 24.
    pub fn power_status_read(&mut self) -> Result<PowerState> {
        match self.exchange("ka", 0xff)? {
            0 => Ok(PowerState::Off),
            1 => Ok(PowerState::On),
            _ => Err(Error::InvalidReply),
        }
    }
    /// Set power (ka). LG LK59/LK61/LK62 MFL70380002, External Control Device Setup §§1–5 and 24.
    pub fn set_power(&mut self, state: PowerState) -> Result<()> {
        self.exchange("ka", u8::from(state == PowerState::On))
            .map(drop)
    }
    /// Read the input (xb). LG LK59/LK61/LK62 MFL70380002, External Control Device Setup §§1–5 and 24.
    pub fn input(&mut self) -> Result<Input> {
        match self.exchange("xb", 0xff)? {
            0xff => Err(Error::InvalidReply),
            v => Ok(Input(v)),
        }
    }
    /// Set the model-specific input (xb). LG LK59/LK61/LK62 MFL70380002, External Control Device Setup §§1–5 and 24.
    pub fn set_input(&mut self, input: Input) -> Result<()> {
        if input.0 == 0xff {
            return Err(
                io::Error::new(io::ErrorKind::InvalidInput, "FF is reserved for queries").into(),
            );
        }
        self.exchange("xb", input.0).map(drop)
    }
    /// Read volume (kf). LG LK59/LK61/LK62 MFL70380002, External Control Device Setup §§1–5 and 24.
    pub fn volume(&mut self) -> Result<u8> {
        match self.exchange("kf", 0xff)? {
            v @ 0..=100 => Ok(v),
            _ => Err(Error::InvalidReply),
        }
    }
    /// Set volume from 0 to 100 (kf). LG LK59/LK61/LK62 MFL70380002, External Control Device Setup §§1–5 and 24.
    pub fn set_volume(&mut self, level: u8) -> Result<()> {
        if level > 100 {
            return Err(Error::InvalidLevel);
        }
        self.exchange("kf", level).map(drop)
    }
    /// Read screen blanking (kd, 00 or 01). LG LK59/LK61/LK62 MFL70380002, External Control Device Setup §§1–5 and 24.
    pub fn screen_muted(&mut self) -> Result<bool> {
        match self.exchange("kd", 0xff)? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(Error::InvalidReply),
        }
    }
    /// Blank or restore the picture (kd). LG LK59/LK61/LK62 MFL70380002, External Control Device Setup §§1–5 and 24.
    pub fn set_screen_muted(&mut self, muted: bool) -> Result<()> {
        self.exchange("kd", muted.into()).map(drop)
    }
}
