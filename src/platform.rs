//! webOS Signage generations, the display series that ship with each one, and
//! the remote management paths a generation offers.
//!
//! The serial profiles in [`crate::commands`] follow individual model guides.
//! This module tells you which generation a model belongs to, which profile is
//! the closest match, and whether network power control, Wake-on-LAN or port
//! blocking can be expected. The series tables list known members of each
//! generation and are not complete. A model that does not match returns `None`,
//! not a guess.
//!
//! ```
//! use lg_rs::platform::Platform;
//! let p = Platform::for_model("55SM5KE-B").unwrap();
//! assert_eq!(p, Platform::V4_0);
//! assert!(p.network_ready());
//! assert_eq!(p.nearest_profile(), "led");
//! assert_eq!(Platform::for_model("75UH5C-B"), Some(Platform::V2_0));
//! assert_eq!(Platform::for_model("55UH5C-B"), Some(Platform::V3_0));
//! ```

/// A webOS Signage generation. From 2022 releases are numbered by year,
/// with the matching webOS release noted in [`Platform::name`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Platform {
    V1_0,
    V2_0,
    V3_0,
    /// Also called 3.0+.
    V3_2,
    V4_0,
    V4_1,
    V6_0,
    V6_1,
    /// webOS 7.0.
    V22,
    /// webOS 7.5.
    V23,
    /// webOS 8.0.
    V24,
}

/// A series code, optionally limited to screen sizes in inches.
struct Series {
    code: &'static str,
    sizes: &'static [u16],
}
const fn any(code: &'static str) -> Series {
    Series { code, sizes: &[] }
}
const fn sized(code: &'static str, sizes: &'static [u16]) -> Series {
    Series { code, sizes }
}

const V1_0: &[Series] = &[
    any("LS55A"),
    any("LS53A"),
    any("LS75A"),
    any("MS75A"),
    any("LS73B"),
    any("XS2B"),
    any("XF2B"),
    any("XF3C"),
    any("XS2C"),
];
const V2_0: &[Series] = &[
    any("VH7B"),
    any("SM3B"),
    any("SM5B"),
    any("SM5KB"),
    any("UH5B"),
    sized("UH5C", &[75, 86]),
    any("UM3C"),
    any("BH5C"),
    any("BH7D"),
];
const V3_0: &[Series] = &[any("SM5C"), sized("UH5C", &[49, 55, 65])];
const V3_2: &[Series] = &[any("SM5D"), any("WP320")];
const V4_0: &[Series] = &[any("SH7E"), any("SM5KE"), any("WP400"), any("LAA015F")];
const V4_1: &[Series] = &[
    any("UM3F"),
    any("UM3DF"),
    any("UH5F"),
    any("UH7F"),
    any("SM3G"),
];
const V6_0: &[Series] = &[
    any("BH7N"),
    any("UH5N"),
    any("UM5N"),
    any("UH5J"),
    any("UH7J"),
    any("UL3J"),
    any("SM5J"),
];
const V6_1: &[Series] = &[any("XE3P"), any("XE4P"), any("UL3Q"), any("UL5Q")];
const V22: &[Series] = &[any("CPAD")];
const V23: &[Series] = &[any("EW5TP"), any("EW5P")];
const V24: &[Series] = &[any("UP5Q"), any("UP5R"), any("UH5Q"), any("UH7Q")];

/// Split `55UH5C-B` into size 55 and series `UH5C`. The region suffix after
/// `-` or `.` is ignored. Model names without a leading size return `None`.
fn split(model: &str) -> (Option<u16>, String) {
    let model = model.trim();
    let base = model.split(['-', '.', ' ']).next().unwrap_or("");
    let digits = base.bytes().take_while(u8::is_ascii_digit).count();
    let size = base[..digits].parse().ok();
    (size, base[digits..].to_ascii_uppercase())
}

impl Platform {
    /// Every generation, oldest first.
    pub const ALL: &'static [Self] = &[
        Self::V1_0,
        Self::V2_0,
        Self::V3_0,
        Self::V3_2,
        Self::V4_0,
        Self::V4_1,
        Self::V6_0,
        Self::V6_1,
        Self::V22,
        Self::V23,
        Self::V24,
    ];

    /// Display name, for example `webOS Signage 3.2 (3.0+)`.
    pub fn name(self) -> &'static str {
        match self {
            Self::V1_0 => "webOS Signage 1.0",
            Self::V2_0 => "webOS Signage 2.0",
            Self::V3_0 => "webOS Signage 3.0",
            Self::V3_2 => "webOS Signage 3.2 (3.0+)",
            Self::V4_0 => "webOS Signage 4.0",
            Self::V4_1 => "webOS Signage 4.1",
            Self::V6_0 => "webOS Signage 6.0",
            Self::V6_1 => "webOS Signage 6.1",
            Self::V22 => "webOS Signage 22 (7.0)",
            Self::V23 => "webOS Signage 23 (7.5)",
            Self::V24 => "webOS Signage 24 (8.0)",
        }
    }

    fn table(self) -> &'static [Series] {
        match self {
            Self::V1_0 => V1_0,
            Self::V2_0 => V2_0,
            Self::V3_0 => V3_0,
            Self::V3_2 => V3_2,
            Self::V4_0 => V4_0,
            Self::V4_1 => V4_1,
            Self::V6_0 => V6_0,
            Self::V6_1 => V6_1,
            Self::V22 => V22,
            Self::V23 => V23,
            Self::V24 => V24,
        }
    }

    /// Known series codes for this generation, without size or region.
    pub fn series(self) -> impl Iterator<Item = &'static str> {
        self.table().iter().map(|s| s.code)
    }

    /// Look up the generation of a model name such as `49UH5F-H` or `SM5KE`.
    /// Matching is case-insensitive. Some series span two generations by
    /// screen size (UH5C), so give the full model name when possible.
    pub fn for_model(model: &str) -> Option<Self> {
        let (size, series) = split(model);
        if series.is_empty() {
            return None;
        }
        Self::ALL.iter().copied().find(|p| {
            p.table().iter().any(|s| {
                s.code == series
                    && (s.sizes.is_empty() || size.is_some_and(|n| s.sizes.contains(&n)))
            })
        })
    }

    /// The `commands` module whose command set is closest to this generation.
    /// 6.1 (UL3Q/UL5Q) lists the same commands as `six`. 23 (EW5P) lists
    /// them without `sn 52` and the HDMI4 Input Manager, which was checked
    /// against the command list only. 22 and 24 have no public command table
    /// yet, so `six` is a guess there. Read a value with `FF` before relying
    /// on a write.
    pub fn nearest_profile(self) -> &'static str {
        match self {
            Self::V1_0 => "ls75",
            Self::V2_0 => "webos2",
            Self::V3_0 => "webos3",
            Self::V3_2 => "signage",
            Self::V4_0 => "led",
            Self::V4_1 => "uh5f",
            Self::V6_0 | Self::V6_1 | Self::V22 | Self::V23 | Self::V24 => "six",
        }
    }

    /// Profile for a model when a profile was written for that series,
    /// otherwise [`Platform::nearest_profile`] of its generation.
    pub fn profile_for_model(model: &str) -> Option<&'static str> {
        let (_, series) = split(model);
        let exact = match series.as_str() {
            "LS75A" => "ls75",
            "SM5B" | "SM5KB" | "SM3B" => "sm5",
            "SM5C" => "webos3",
            "UH5J" => "uh",
            _ => return Self::for_model(model).map(Self::nearest_profile),
        };
        Some(exact)
    }

    /// The display keeps listening for a network power-on while off
    /// (PM Mode “Network Ready”). Set it from the menu or with the `PmMode`
    /// record of the profile before relying on [`crate::Monitor::connect`]
    /// to wake the display.
    pub fn network_ready(self) -> bool {
        self >= Self::V4_0
    }

    /// The wired port wakes the display from a magic packet once
    /// Wake-on-LAN is enabled. Up to 3.0 the setting is in the installer
    /// menu (hold SETTINGS, then 0000). From 3.2 it is under
    /// General > Power, or `WakeOnLan` (`fw`) over serial.
    pub fn wake_on_lan(self) -> bool {
        true
    }

    /// Ports can be blocked on the display (General > Network > Port Control).
    /// See [`Platform::port_control_firmware`] for the minimum firmware.
    pub fn port_control(self) -> bool {
        self >= Self::V3_2
    }

    /// Earliest firmware with port blocking, where it was added by update.
    pub fn port_control_firmware(self) -> Option<&'static str> {
        match self {
            Self::V3_2 => Some("04.03.10"),
            Self::V4_0 => Some("04.02.05"),
            _ => None,
        }
    }
}

impl std::fmt::Display for Platform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// Transport layer of a reserved port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    Tcp,
    Udp,
}

/// A port that webOS Signage reserves for a built-in service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Port {
    pub number: u16,
    pub transport: Transport,
    pub purpose: &'static str,
    /// Blocking this port stops a built-in app or service.
    pub required: bool,
}

const fn port(number: u16, transport: Transport, purpose: &'static str, required: bool) -> Port {
    Port {
        number,
        transport,
        purpose,
        required,
    }
}

/// Set-ID command service. Accepts the serial frames, for example `ka 01 01`.
pub const CONTROL_PORT: u16 = 9761;
/// UDP port used to find displays on the local network.
pub const DISCOVERY_PORT: u16 = 9760;
/// SNMP agent port. See [`crate::management::Control`].
pub const SNMP_PORT: u16 = 161;

use Transport::{Tcp, Udp};
/// Ports reserved by webOS Signage, for firewall rules and port blocking.
/// The display opens further ephemeral ports for P2P sharing
/// (about 49152–65535) and UPnP (about 1000–3000).
pub const RESERVED_PORTS: &[Port] = &[
    port(53, Udp, "DNS", false),
    port(80, Tcp, "HTTP", false),
    port(123, Udp, "NTP", false),
    port(SNMP_PORT, Udp, "SNMP", false),
    port(443, Tcp, "HTTPS and web gateway", true),
    port(1127, Tcp, "P2P share", true),
    port(1900, Udp, "UPnP discovery", true),
    port(3737, Tcp, "Control Manager", true),
    port(3777, Tcp, "Group Manager", true),
    port(6464, Tcp, "network content sync", false),
    port(6950, Udp, "SuperSign W discovery", false),
    port(6960, Udp, "SuperSign Premium discovery", false),
    port(6980, Udp, "content sync distribution", false),
    port(8153, Tcp, "on-device IDCAP WebSocket", false),
    port(9080, Tcp, "SCAP web gateway", true),
    port(9721, Tcp, "content sync distribution", false),
    port(DISCOVERY_PORT, Udp, "network discovery", false),
    port(CONTROL_PORT, Tcp, "network control", false),
    port(9922, Tcp, "Developer Mode, open only while enabled", false),
    port(9998, Tcp, "web inspector", false),
    port(10000, Tcp, "commercial TV remote management", false),
    port(10002, Tcp, "commercial TV remote management", false),
    port(10009, Tcp, "built-in LG service", false),
    port(16550, Udp, "Beanstaller discovery", false),
    port(16551, Tcp, "Beanstaller file transfer", false),
    port(41794, Tcp, "Crestron", false),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_lookup() {
        for (model, platform) in [
            ("42LS75A-5B", Platform::V1_0),
            ("55xf3c", Platform::V1_0),
            ("55SM5KB-B", Platform::V2_0),
            ("86UH5C", Platform::V2_0),
            ("49UH5C-B", Platform::V3_0),
            ("43SM5C-B", Platform::V3_0),
            ("49SM5D-B", Platform::V3_2),
            ("65WP320", Platform::V3_2),
            ("LAA015F", Platform::V4_0),
            ("49UM3DF-H", Platform::V4_1),
            ("22SM3G-B", Platform::V4_1),
            ("37BH7N", Platform::V6_0),
            ("55UL3J-B", Platform::V6_0),
            ("55XE4P", Platform::V6_1),
            ("86UL5Q-B", Platform::V6_1),
            ("CPAD", Platform::V22),
            ("30EW5TP", Platform::V23),
            ("55EW5P", Platform::V23),
            ("65UP5R-B", Platform::V24),
            ("43UH7Q", Platform::V24),
        ] {
            assert_eq!(Platform::for_model(model), Some(platform), "{model}");
        }
        for unknown in ["", "-B", "55", "55UH5", "43UH5C", "OLED55C6P"] {
            assert_eq!(Platform::for_model(unknown), None, "{unknown}");
        }
    }

    #[test]
    fn profiles() {
        assert_eq!(Platform::profile_for_model("55SM5KB"), Some("sm5"));
        assert_eq!(Platform::profile_for_model("49LS75A"), Some("ls75"));
        // No public source ties these series to the 47WV50 command set.
        assert_eq!(Platform::profile_for_model("55XS2C"), Some("ls75"));
        assert_eq!(Platform::profile_for_model("49XF3C-B"), Some("ls75"));
        assert_eq!(Platform::profile_for_model("65UH5J-H"), Some("uh"));
        assert_eq!(Platform::profile_for_model("55UH5F-H"), Some("uh5f"));
        assert_eq!(Platform::profile_for_model("49UM3DF"), Some("uh5f"));
        assert_eq!(Platform::profile_for_model("LAA015F"), Some("led"));
        assert_eq!(Platform::profile_for_model("55UL3Q-E"), Some("six"));
        assert_eq!(Platform::profile_for_model("55SM5D"), Some("signage"));
        assert_eq!(Platform::profile_for_model("75UH5C"), Some("webos2"));
        assert_eq!(Platform::profile_for_model("65UP5Q"), Some("six"));
        assert_eq!(Platform::profile_for_model("unknown"), None);
    }

    #[test]
    fn capabilities() {
        use Platform::*;
        assert!(!V3_2.network_ready() && V4_0.network_ready() && V24.network_ready());
        assert!(!V3_0.port_control() && V3_2.port_control() && V6_1.port_control());
        assert_eq!(V4_0.port_control_firmware(), Some("04.02.05"));
        assert_eq!(V6_0.port_control_firmware(), None);
        assert!(Platform::ALL.iter().all(|p| p.wake_on_lan()));
        assert!(Platform::ALL.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(V3_2.to_string(), "webOS Signage 3.2 (3.0+)");
        assert!(V1_0.series().any(|s| s == "LS75A"));
    }

    #[test]
    fn ports() {
        let control = RESERVED_PORTS
            .iter()
            .find(|p| p.number == CONTROL_PORT)
            .unwrap();
        assert_eq!(control.transport, Transport::Tcp);
        assert!(RESERVED_PORTS.windows(2).all(|w| w[0].number < w[1].number));
        assert_eq!(RESERVED_PORTS.iter().filter(|p| p.required).count(), 6);
    }
}
