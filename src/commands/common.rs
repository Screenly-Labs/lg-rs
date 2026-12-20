// Included inside the signage and LED profiles. The source macro names the guide.
use super::variable::*;
use std::net::Ipv4Addr;

#[doc=concat!("Product serial number in ASCII (fy). ",source!(),", command 25.")]
pub fn serial_number() -> Request<String> {
    Request::new("fy", "FF".into(), text, false, MAX_ID)
}
#[doc=concat!("Elapsed counter in hexadecimal (dl). ",source!(),", command 24. No unit assumed.")]
pub fn elapsed() -> Request<u64> {
    Request::new("dl", "FF".into(), number, false, MAX_ID)
}
#[doc=concat!("Software version (fz). ",source!(),", command 26. Retains the original version string.")]
pub fn software_version() -> Request<String> {
    Request::new("fz", "FF".into(), text, false, MAX_ID)
}

#[doc=concat!("Manual fail-over priority (mj). ",source!(),", command 43. Select custom mode first.")]
pub fn priorities(ports: &[u8]) -> Result<Request<Vec<u8>>> {
    if ports.is_empty() || !ports.iter().copied().all(priority_port) {
        return Err(Error::InvalidField("priority input"));
    }
    Ok(Request::new("mj", pack(ports, " "), list, true, MAX_ID))
}
#[doc=concat!("Stage IP mode (sn 80). ",source!(),", Network Settings.")]
pub fn stage_ip(mode: IpMode) -> Request<IpMode> {
    Request::new("sn 80", mode.encode(), IpMode::parse, true, MAX_ID)
}
#[doc=concat!("Read staged IP mode (sn 80). ",source!(),", Network Settings.")]
pub fn staged_ip() -> Request<IpMode> {
    Request::new("sn 80", "FF".into(), IpMode::parse, false, MAX_ID)
}
#[doc=concat!("Stage DNS (sn 81). ",source!(),", Network Settings.")]
pub fn stage_dns(address: Ipv4Addr) -> Request<Ipv4Addr> {
    Request::new("sn 81", ip(address), parse_ip, true, MAX_ID)
}
#[doc=concat!("Read staged DNS (sn 81). ",source!(),", Network Settings.")]
pub fn staged_dns() -> Request<Ipv4Addr> {
    Request::new("sn 81", "FF".into(), parse_ip, false, MAX_ID)
}

#[doc=concat!("Read one brightness entry (ss). ",source!(),", Brightness Scheduling.")]
pub fn brightness_at(slot: Slot) -> Result<Request<BrightnessSchedule>> {
    Ok(Request::new(
        "ss",
        format!("F{} FF FF", slot.index(6)?),
        BrightnessSchedule::parse,
        false,
        MAX_ID,
    ))
}
#[doc=concat!("Read brightness schedule list (ss). ",source!(),", Brightness Scheduling.")]
pub fn brightness_list() -> Request<Vec<BrightnessSchedule>> {
    Request::new(
        "ss",
        "FF".into(),
        |s| {
            if s.is_empty() || !s.len().is_multiple_of(6) || s.len() > 36 {
                return Err(Error::InvalidReply);
            }
            (0..s.len())
                .step_by(6)
                .map(|i| BrightnessSchedule::parse(&s[i..i + 6]))
                .collect()
        },
        false,
        MAX_ID,
    )
}
#[doc=concat!("Remove brightness schedules (ss). ",source!(),", Brightness Scheduling.")]
pub fn delete_brightness(target: Delete) -> Result<Request<()>> {
    Ok(Request::new(
        "ss",
        format!("{:02X} FF FF", target.code(6)?),
        |_| Ok(()),
        true,
        MAX_ID,
    ))
}
#[doc=concat!("Remove holiday schedules (sn 9B). ",source!(),", Holiday Setting.")]
pub fn delete_holiday(target: Delete) -> Result<Request<()>> {
    Ok(Request::new(
        "sn 9B",
        format!("{:02X}", target.code(7)?),
        |_| Ok(()),
        true,
        MAX_ID,
    ))
}
#[doc=concat!("Holiday schedule (sn 9B). ",source!(),", Holiday Setting.")]
#[derive(Debug, PartialEq, Eq)]
pub enum HolidayEntry {
    Once(SingleHoliday),
    Recurring(Holiday),
}
#[doc=concat!("Read holiday schedule (sn 9B). ",source!(),", Holiday Setting.")]
pub fn holiday_at(slot: Slot) -> Result<Request<HolidayEntry>> {
    Ok(Request::new(
        "sn 9B",
        format!("F{} FF", slot.index(7)?),
        |s| {
            let data = s.get(2..).ok_or(Error::InvalidReply)?;
            if data.len() == 10 {
                SingleHoliday::parse(data).map(HolidayEntry::Once)
            } else {
                Holiday::parse(data).map(HolidayEntry::Recurring)
            }
        },
        false,
        MAX_ID,
    ))
}

impl TileMode {
    /// Pack column and row nibbles. See Tile Mode, command 35.
    pub fn grid(columns: u8, rows: u8) -> Result<Self> {
        if columns > 15 || rows > 15 {
            return Err(Error::InvalidField("tile grid"));
        }
        Ok(Self {
            columns_rows: columns << 4 | rows,
        })
    }
}
impl MultiScreen {
    /// Picture in picture, layout 10. Supply all four input fields (Multi Screen Mode & Input).
    pub fn pip(main: u8, sub1: u8, sub2: u8, sub3: u8) -> Self {
        Self {
            layout: 0x10,
            main,
            sub1,
            sub2,
            sub3,
        }
    }
}
#[doc=concat!("Read current wired settings (sn 82). ",source!(),", Network Settings. The guide does not specify field separators, so the ASCII body is preserved.")]
pub fn current_network() -> Request<String> {
    Request::new("sn 82", "FF".into(), text, false, MAX_ID)
}

impl Power {
    /// Command 01 in the Digital Signage guide.
    pub const OFF: Self = Self { state: 0 };
    /// Command 01 in the Digital Signage guide.
    pub const ON: Self = Self { state: 1 };
    /// Command 01 in the Digital Signage guide. Some sets support only on/off.
    pub const REBOOT: Self = Self { state: 2 };
}
impl FailOver {
    /// Command 42, disable input fail-over.
    pub const OFF: Self = Self { value: 0 };
    /// Command 42, automatic source selection.
    pub const AUTO: Self = Self { value: 1 };
    /// Command 42, use the custom priority list.
    pub const CUSTOM: Self = Self { value: 2 };
}
impl MultiScreen {
    /// Picture by picture with two, three or four panes. The four input
    /// fields follow the Multi Screen Mode & Input transmission table.
    pub fn pbp(panes: u8, ports: [u8; 4]) -> Result<Self> {
        if !(2..=4).contains(&panes) {
            return Err(Error::InvalidField("panes"));
        }
        let [main, sub1, sub2, sub3] = ports;
        let v = Self {
            layout: 0x20 + panes,
            main,
            sub1,
            sub2,
            sub3,
        };
        v.validate()?;
        Ok(v)
    }
}

#[doc=concat!("Current IP, mask, gateway and DNS (sn 82 FF). ",source!(),", Network Settings. Accepts packed or space-separated 12-digit fields. LG leaves the separator unspecified. Use current_network for other layouts.")]
pub fn wired_network()->Request<WiredNetwork>{
 Request::new("sn 82","FF".into(),WiredNetwork::parse,false,MAX_ID)
}
