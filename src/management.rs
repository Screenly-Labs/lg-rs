//! On-device queries, SNMP control objects and network notifications with
//! caller-provided transports.
//! See [TV Device Information, getSystemInfo](https://webostv.developer.lge.com/develop/references/tv-device-information)
//! and [SuperSign Control 1.9, p.59](https://www.lg.com/us/business/display-solutions/supersign-w-lite/downloads/LG_SuperSign_Control_v1_9_0_Eng.pdf#page=59).
use crate::{Error, Result};
use serde_json::{Value, json};

/// LG TV Device Information service for the on-device webOS bridge.
pub const SERVICE: &str = "luna://com.webos.service.tv.systemproperty";
/// LG TV Device Information, getSystemInfo (webOS TV 1.2+).
pub const METHOD: &str = "getSystemInfo";

/// Keys in LG TV Device Information, getSystemInfo. Model and firmware require user agreements.
#[derive(Clone, Copy, Debug)]
pub enum Property {
    Model,
    Firmware,
    Sdk,
    Uhd,
    ThreeD,
    Board,
}
impl Property {
    fn key(self) -> &'static str {
        match self {
            Self::Model => "modelName",
            Self::Firmware => "firmwareVersion",
            Self::Sdk => "sdkVersion",
            Self::Uhd => "UHD",
            Self::ThreeD => "_3d",
            Self::Board => "boardType",
        }
    }
}
/// Build getSystemInfo parameters per LG TV Device Information, Call parameters.
/// Board requires TV 2.0+ and is unavailable on the emulator.
pub fn parameters(keys: &[Property], subscribe: bool) -> Result<Value> {
    if keys.is_empty() {
        return Err(Error::InvalidField("keys"));
    }
    Ok(json!({"keys":keys.iter().map(|p|p.key()).collect::<Vec<_>>(),"subscribe":subscribe}))
}

/// A single response or subscription delta. Missing fields convey no information.
#[derive(Debug, PartialEq, Eq)]
pub struct Info {
    pub model: Option<String>,
    pub firmware: Option<String>,
    pub sdk: Option<String>,
    pub board: Option<String>,
    pub uhd: Option<bool>,
    pub three_d: Option<bool>,
}
/// Decode LG TV Device Information, getSystemInfo, Call returns and Remarks.
pub fn parse_info(bytes: &[u8]) -> Result<Info> {
    let v: Value = serde_json::from_slice(bytes).map_err(|_| Error::InvalidReply)?;
    match v["returnValue"].as_bool() {
        Some(true) => (),
        Some(false) => return Err(Error::NegativeAck),
        None => return Err(Error::InvalidReply),
    }
    let string = |p: Property| {
        v.get(p.key())
            .map(|x| x.as_str().ok_or(Error::InvalidReply))
            .transpose()
    };
    let flag = |p| {
        string(p)?
            .map(|x| x.parse::<bool>().map_err(|_| Error::InvalidReply))
            .transpose()
    };
    use Property::*;
    Ok(Info {
        model: string(Model)?.map(String::from),
        firmware: string(Firmware)?.map(String::from),
        sdk: string(Sdk)?.map(String::from),
        board: string(Board)?.map(String::from),
        uhd: flag(Uhd)?,
        three_d: flag(ThreeD)?,
    })
}

/// SNMP value supplied by the caller's receiver.
#[derive(Debug, Clone, Copy)]
pub enum Binding<'a> {
    Integer(i32),
    Octets(&'a [u8]),
}
/// SuperSign Control 1.9 p.59 common, player and display notifications.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Disconnected,
    Offline,
    PowerOff,
    CpuTemperature(i32),
    CpuPercent(u8),
    Resolution(u32, u32),
    StoragePercent(u8),
    SignalError,
    BoardTemperature(i32),
    FanError,
    BacklightError,
    PixelSensorError,
    DoorOpened,
}

/// Decode one SuperSign Control 1.9 p.59 SNMP trap binding using its full OID.
pub fn event(oid: &[u32], value: Binding<'_>) -> Result<Event> {
    use Binding::*;
    use Event::*;
    let &[1, 3, 6, 1, 4, 1, 7824, 300, 3, id] = oid else {
        return Err(Error::Unsupported);
    };
    Ok(match (id, value) {
        (1000, Octets(b"disconnected")) => Disconnected,
        (1007, Octets(b"lost")) => Offline,
        (1, Octets(b"off")) => PowerOff,
        (1001, Integer(n)) => CpuTemperature(n),
        (26, Integer(n)) => BoardTemperature(n),
        (1002, Integer(n @ 0..=100)) => CpuPercent(n as u8),
        (1005, Integer(n @ 0..=100)) => StoragePercent(n as u8),
        (1004, Octets(b)) => {
            let (w, h) = std::str::from_utf8(b)
                .ok()
                .and_then(|s| s.split_once('x'))
                .ok_or(Error::InvalidReply)?;
            let dimension = |s: &str| {
                s.parse::<u32>()
                    .ok()
                    .filter(|_| s.bytes().all(|b| b.is_ascii_digit()))
                    .ok_or(Error::InvalidReply)
            };
            Resolution(dimension(w)?, dimension(h)?)
        }
        (25, Octets(b"error")) => SignalError,
        (30, Octets(b"error")) => FanError,
        (32, Octets(b"error")) => BacklightError,
        (2001, Octets(b"error")) => PixelSensorError,
        (2002, Octets(b"opened")) => DoorOpened,
        (1 | 25 | 26 | 30 | 32 | 1000..=1002 | 1004 | 1005 | 1007 | 2001 | 2002, _) => {
            return Err(Error::InvalidReply);
        }
        _ => return Err(Error::Unsupported),
    })
}

/// Community string signage displays use for SNMP v2c reads and writes.
/// Change it on the display where the menu allows it.
pub const SNMP_COMMUNITY: &str = "lgecommer";

/// Prefix shared by the control objects and the notifications decoded by
/// [`event`] (`1.3.6.1.4.1.7824.300.3`).
pub const SNMP_PREFIX: [u32; 9] = [1, 3, 6, 1, 4, 1, 7824, 300, 3];

/// Control objects in the signage SNMP agent (v2c, UDP 161, see
/// [`crate::platform::SNMP_PORT`] and [`SNMP_COMMUNITY`]). Every value is an
/// octet string of at most 32 bytes. Apart from power off the agent does not
/// define a value format, so test writes against the target display.
/// Supply your own SNMP client.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Control {
    /// Write only. `b"0"` turns the display off. SNMP cannot turn it back on;
    /// use [`crate::wol`] or a network-ready display.
    Power,
    InputSelect,
    AspectRatio,
    ScreenMute,
    VolumeMute,
    VolumeControl,
    Contrast,
    Brightness,
    Color,
    Tint,
    Sharpness,
    OsdSelect,
    RemoteControlLock,
    Balance,
    Standard3d,
    ColorTemperature,
    Extended3d,
    IsmMethod,
    EnergySaving,
    AutoConfiguration,
    ChannelTuning,
    ChannelAddDelete,
    /// Write only. Sends a remote control key.
    Key,
}

impl Control {
    /// Every object in OID order.
    pub const ALL: &'static [Self] = {
        use Control::*;
        &[
            Power,
            InputSelect,
            AspectRatio,
            ScreenMute,
            VolumeMute,
            VolumeControl,
            Contrast,
            Brightness,
            Color,
            Tint,
            Sharpness,
            OsdSelect,
            RemoteControlLock,
            Balance,
            Standard3d,
            ColorTemperature,
            Extended3d,
            IsmMethod,
            EnergySaving,
            AutoConfiguration,
            ChannelTuning,
            ChannelAddDelete,
            Key,
        ]
    };
    /// Longest accepted value.
    pub const MAX_LEN: usize = 32;
    /// Value for a [`Control::Power`] write that turns the display off.
    pub const POWER_OFF: &'static [u8] = b"0";

    /// Last OID arc, 1 to 23.
    pub fn index(self) -> u32 {
        self as u32 + 1
    }
    /// Full object identifier, without the `.0` instance suffix.
    pub fn oid(self) -> [u32; 10] {
        let mut oid = [0; 10];
        oid[..9].copy_from_slice(&SNMP_PREFIX);
        oid[9] = self.index();
        oid
    }
    /// Find the object for a full OID, with or without the `.0` suffix.
    pub fn from_oid(oid: &[u32]) -> Option<Self> {
        let oid = oid.strip_suffix(&[0]).unwrap_or(oid);
        match oid.strip_prefix(&SNMP_PREFIX[..])? {
            &[n @ 1..=23] => Some(Self::ALL[n as usize - 1]),
            _ => None,
        }
    }
    /// Dotted form for SNMP tools, for example `1.3.6.1.4.1.7824.300.3.1`.
    pub fn dotted(self) -> String {
        self.oid().map(|n| n.to_string()).join(".")
    }
    /// The agent answers GET for this object.
    pub fn readable(self) -> bool {
        !matches!(self, Self::Power | Self::Key)
    }
    /// Check a SET value (0 to 32 octets) and return it unchanged.
    pub fn value(self, value: &[u8]) -> Result<&[u8]> {
        if value.len() > Self::MAX_LEN {
            return Err(Error::InvalidField("value"));
        }
        Ok(value)
    }
    /// Check a GET reply.
    pub fn parse(self, value: Binding<'_>) -> Result<&[u8]> {
        match value {
            _ if !self.readable() => Err(Error::Unsupported),
            Binding::Octets(b) if b.len() <= Self::MAX_LEN => Ok(b),
            _ => Err(Error::InvalidReply),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn device_information() {
        // LG TV Device Information, getSystemInfo key table and subscription remarks.
        use Property::*;
        assert_eq!(
            parameters(&[Board, Firmware, Model, Sdk, Uhd, ThreeD], true).unwrap(),
            json!({"keys":["boardType","firmwareVersion","modelName","sdkVersion","UHD","_3d"],"subscribe":true})
        );
        let i=parse_info(br#"{"returnValue":true,"modelName":"LB6700AKR","sdkVersion":"2.0.0","boardType":"H15_ATSC_US","UHD":"true","_3d":"false","firmwareVersion":"test"}"#).unwrap();
        assert_eq!(
            i,
            Info {
                model: Some("LB6700AKR".into()),
                sdk: Some("2.0.0".into()),
                firmware: Some("test".into()),
                board: Some("H15_ATSC_US".into()),
                uhd: Some(true),
                three_d: Some(false)
            }
        );
        assert_eq!(
            parse_info(br#"{"returnValue":true,"modelName":"WEBOS2"}"#)
                .unwrap()
                .uhd,
            None
        );
        for bad in [
            r#"{"returnValue":false}"#,
            r#"{"returnValue":true,"UHD":"yes"}"#,
            "{}",
        ] {
            assert!(parse_info(bad.as_bytes()).is_err())
        }
    }
    #[test]
    fn snmp_control() {
        use Control::*;
        assert_eq!(Power.dotted(), "1.3.6.1.4.1.7824.300.3.1");
        assert_eq!(Key.oid(), [1, 3, 6, 1, 4, 1, 7824, 300, 3, 23]);
        assert_eq!(Control::ALL.len(), 23);
        for &c in Control::ALL {
            assert_eq!(Control::from_oid(&c.oid()), Some(c));
            let mut instance = c.oid().to_vec();
            instance.push(0);
            assert_eq!(Control::from_oid(&instance), Some(c));
        }
        assert_eq!(
            Control::from_oid(&[1, 3, 6, 1, 4, 1, 7824, 300, 3, 24]),
            None
        );
        assert_eq!(
            Control::from_oid(&[1, 3, 6, 1, 4, 1, 7824, 300, 3, 1000]),
            None
        );
        assert_eq!(Control::from_oid(&[1, 3, 6, 1, 4, 1, 7824, 300, 3]), None);
        assert_eq!(Power.value(Control::POWER_OFF).unwrap(), b"0");
        assert!(VolumeControl.value(&[b'1'; 32]).is_ok());
        assert!(VolumeControl.value(&[b'1'; 33]).is_err());
        assert_eq!(VolumeControl.value(b"").unwrap(), b"");
        assert_eq!(Brightness.parse(Binding::Octets(b"")).unwrap(), b"");
        assert_eq!(
            Brightness
                .parse(Binding::Octets(&[b'1'; 32]))
                .unwrap()
                .len(),
            32
        );
        assert!(!Power.readable() && !Key.readable() && Brightness.readable());
        assert_eq!(Brightness.parse(Binding::Octets(b"50")).unwrap(), b"50");
        assert!(matches!(
            Power.parse(Binding::Octets(b"1")),
            Err(Error::Unsupported)
        ));
        assert!(Brightness.parse(Binding::Integer(50)).is_err());
        assert!(Brightness.parse(Binding::Octets(&[b'0'; 33])).is_err());
        // The notification table shares the prefix.
        assert_eq!(
            event(&Power.oid(), Binding::Octets(b"off")).unwrap(),
            Event::PowerOff
        );
    }
    #[test]
    fn traps() {
        // SuperSign Control 1.9 p.59 SNMP trap table, including its resolution example.
        use Binding::*;
        use Event::*;
        let parse = |id, v| event(&[1, 3, 6, 1, 4, 1, 7824, 300, 3, id], v);
        let error = Octets(b"error");
        for (id, v, e) in [
            (1000, Octets(b"disconnected"), Disconnected),
            (1007, Octets(b"lost"), Offline),
            (1, Octets(b"off"), PowerOff),
            (1001, Integer(42), CpuTemperature(42)),
            (1002, Integer(100), CpuPercent(100)),
            (1004, Octets(b"1920x1080"), Resolution(1920, 1080)),
            (1005, Integer(0), StoragePercent(0)),
            (25, error, SignalError),
            (26, Integer(30), BoardTemperature(30)),
            (30, error, FanError),
            (32, error, BacklightError),
            (2001, error, PixelSensorError),
            (2002, Octets(b"opened"), DoorOpened),
        ] {
            assert_eq!(parse(id, v).unwrap(), e)
        }
        for (id, v) in [
            (1002, Integer(101)),
            (1005, Integer(-1)),
            (1004, Octets(b"x")),
            (30, Integer(1)),
            (99, error),
        ] {
            assert!(parse(id, v).is_err())
        }
    }
}
