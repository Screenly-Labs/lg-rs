//! [LG NetCast UDAP 2.0](https://webostv.developer.lge.com/assets/netcast/NetCast-UDAP.pdf).
//! Page references below refer to this specification. Supply UDP and HTTP clients.
//! Use the discovered endpoint, a caller-defined User-Agent (p.26), and UTF-8.
//! Treat the pairing request body as sensitive. Do not log it.
use crate::{Error, Result};
use Error::InvalidReply as Bad;
use std::{collections::BTreeMap, net::Ipv4Addr};

/// M-SEARCH and B-SEARCH targets (pp.7–11, 41, 55, 61, 69).
#[derive(Clone, Copy, Debug)]
pub enum Service {
    Root,
    Remote,
    Text,
    MobileHome,
    AppToApp,
}
impl Service {
    /// Build discovery with the example MX of three seconds (pp.7,11).
    pub fn search(self, broadcast: bool, agent: &str) -> Result<(&'static str, String)> {
        if agent.is_empty() || agent.chars().any(char::is_control) {
            return Err(Error::InvalidField("agent"));
        }
        let (method, host) = if broadcast {
            ("B-SEARCH", "255.255.255.255:1990")
        } else {
            ("M-SEARCH", "239.255.255.250:1900")
        };
        let target = match self {
            Self::Root => "udap:rootservice",
            Self::Remote => "urn:schemas-udap:service:netrcu:1",
            Self::Text => "urn:schemas-udap:service:smartText:1",
            Self::MobileHome => "urn:schemas-udap:service:mobilehome:1",
            Self::AppToApp => "urn:schemas-udap:service:AppToApp:1",
        };
        Ok((
            host,
            format!(
                "{method} * HTTP/1.1\r\nHOST: {host}\r\nMAN: \"ssdp:discover\"\r\nMX: 3\r\nST: {target}\r\nUSER-AGENT: {agent}\r\n\r\n"
            ),
        ))
    }
}
/// Extract the description location (p.9). Check its origin against the packet source before fetching.
pub fn location(reply: &str) -> Result<&str> {
    let mut lines = reply.lines();
    if lines.next() != Some("HTTP/1.1 200 OK") {
        return Err(Bad);
    }
    lines
        .take_while(|s| !s.is_empty())
        .filter_map(|s| s.split_once(':'))
        .find(|(k, _)| k.eq_ignore_ascii_case("location"))
        .map(|(_, v)| v.trim())
        .filter(|v| v.starts_with("http://"))
        .ok_or(Bad)
}
/// HTTP request parts (pp.19–31, 69–73). No automatic redirects or retries.
pub struct Request {
    pub method: &'static str,
    pub path: String,
    pub content_type: Option<&'static str>,
    pub body: String,
}
fn get(path: String) -> Request {
    Request {
        method: "GET",
        path,
        content_type: None,
        body: String::new(),
    }
}
fn xml(kind: &str, name: &str, params: &[(&str, String)]) -> Request {
    let mut body = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><envelope><api type="{kind}"><name>{name}</name>"#
    );
    for (tag, value) in params {
        let v = value
            .replace('&', "&amp;")
            .replace('\n', "&#10;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;");
        body.push_str(&format!("<{tag}>{v}</{tag}>"));
    }
    body.push_str("</api></envelope>");
    Request {
        method: "POST",
        path: format!("/udap/api/{kind}"),
        content_type: Some("text/xml; charset=utf-8"),
        body,
    }
}
/// Pairing and address updates (pp.19–24). The callback port belongs to the controller.
pub enum Pairing<'a> {
    ShowKey,
    Hello { key: &'a str, port: u16 },
    Bye(u16),
    Update { new: Ipv4Addr, expired: Ipv4Addr },
}
impl<'a> Pairing<'a> {
    /// Validate a pairing key before building hello (p.19). Keep leading zeroes.
    pub fn hello(key: &'a str, port: u16) -> Result<Self> {
        if key.len() != 6 || !key.bytes().all(|b| b.is_ascii_digit()) {
            return Err(Error::InvalidField("pairing key"));
        }
        Ok(Self::Hello { key, port })
    }

    /// Encode the pairing XML (pp.19–24).
    pub fn request(self) -> Request {
        match self {
            Self::ShowKey => xml("pairing", "showKey", &[]),
            Self::Hello { key, port } => xml(
                "pairing",
                "hello",
                &[("value", key.into()), ("port", port.to_string())],
            ),
            Self::Bye(port) => xml("pairing", "byebye", &[("port", port.to_string())]),
            Self::Update { new, expired } => xml(
                "pairing",
                "update",
                &[("value", new.to_string()), ("expire", expired.to_string())],
            ),
        }
    }
}
/// Decimal virtual key, Annex A pp.74–76. These differ from RS-232 key codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key(u16);
impl TryFrom<u16> for Key {
    type Error = Error;
    fn try_from(n: u16) -> Result<Self> {
        match n {
            1..=15 | 20..=52 | 400..=417 => Ok(Self(n)),
            _ => Err(Error::InvalidField("virtual key")),
        }
    }
}
/// Mobile Home app identifier, pp.62–67, 70–73. Preserves leading zeros.
#[derive(Clone, Copy)]
pub struct AppId<'a>(&'a str);
impl<'a> TryFrom<&'a str> for AppId<'a> {
    type Error = Error;
    fn try_from(v: &'a str) -> Result<Self> {
        if (1..=16).contains(&v.len()) && v.bytes().all(|c| c.is_ascii_hexdigit()) {
            Ok(Self(v))
        } else {
            Err(Error::InvalidField("AUID"))
        }
    }
}
/// Controller commands (pp.42–45 and 62–63).
pub enum Command<'a> {
    /// HandleKeyInput, p.42.
    Key(Key),
    /// HandleTouchMove, p.43.
    Move(i32, i32),
    /// HandleTouchClick, p.44.
    Click,
    /// HandleTouchWheel, p.44.
    WheelUp,
    WheelDown,
    /// HandleChannelChange, p.45. Use the host's channel list.
    Channel {
        major: u32,
        minor: u32,
        source_index: u32,
        physical: u32,
    },
    /// AppExecute, p.62.
    Execute(AppId<'a>, &'a str, &'a str),
    /// AppTerminate, p.63.
    Terminate(AppId<'a>, &'a str),
}
impl Command<'_> {
    /// Build a command POST (pp.27–28).
    pub fn request(self) -> Request {
        let cmd = |name, p| xml("command", name, p);
        match self {
            Self::Key(Key(k)) => cmd("HandleKeyInput", &[("value", k.to_string())]),
            Self::Move(x, y) => cmd(
                "HandleTouchMove",
                &[("x", x.to_string()), ("y", y.to_string())],
            ),
            Self::Click => cmd("HandleTouchClick", &[]),
            Self::WheelUp | Self::WheelDown => cmd(
                "HandleTouchWheel",
                &[(
                    "value",
                    if matches!(self, Self::WheelUp) {
                        "up"
                    } else {
                        "down"
                    }
                    .into(),
                )],
            ),
            Self::Channel {
                major,
                minor,
                source_index,
                physical,
            } => cmd(
                "HandleChannelChange",
                &[
                    ("major", major.to_string()),
                    ("minor", minor.to_string()),
                    ("sourceIndex", source_index.to_string()),
                    ("physicalNum", physical.to_string()),
                ],
            ),
            Self::Execute(id, name, content) => cmd(
                "AppExecute",
                &[
                    ("auid", id.0.into()),
                    ("appname", name.into()),
                    ("contentId", content.into()),
                ],
            ),
            Self::Terminate(id, name) => cmd(
                "AppTerminate",
                &[("auid", id.0.into()), ("appname", name.into())],
            ),
        }
    }
}
/// AppToApp web app operations (pp.69–71).
pub enum Action<'a> {
    Run,
    Terminate,
    Send(&'a str),
}
impl Action<'_> {
    /// Build an AppToApp POST. Supply the message as UTF-8 text.
    pub fn request(self, id: AppId) -> Request {
        let (op, body) = match self {
            Self::Run => ("run", ""),
            Self::Terminate => ("term", ""),
            Self::Send(t) => ("send", t),
        };
        Request {
            method: "POST",
            path: format!("/udap/api/apptoapp/command/{}/{op}", id.0),
            content_type: Some("text/plain; charset=utf-8"),
            body: body.into(),
        }
    }
}
/// Controller-originated events (pp.46,48–49,58).
pub enum Notification<'a> {
    Cursor(bool),
    Ringing(bool),
    Drag(bool),
    Text(Edit, &'a str),
}
/// TextEdited states, p.58.
#[derive(Debug, PartialEq, Eq)]
pub enum Edit {
    Start,
    Editing,
    End,
}
impl Notification<'_> {
    /// Encode an event using the service-specific event path on p.45.
    pub fn request(self) -> Request {
        match self {
            Self::Cursor(b) => xml(
                "event",
                "CursorVisible",
                &[("value", b.to_string()), ("mode", "auto".into())],
            ),
            Self::Ringing(b) => xml(
                "event",
                "CallStateChanged",
                &[("value", if b { "ringon" } else { "ringoff" }.into())],
            ),
            Self::Drag(b) => xml("event", "DragMode", &[("value", b.to_string())]),
            Self::Text(e, t) => xml(
                "event",
                "TextEdited",
                &[
                    (
                        "state",
                        match e {
                            Edit::Start => "EditStart",
                            Edit::Editing => "Editing",
                            Edit::End => "EditEnd",
                        }
                        .into(),
                    ),
                    ("value", t.into()),
                ],
            ),
        }
    }
}

/// UDAP data categories, pp.65–67.
#[derive(Clone, Copy)]
pub enum Category {
    All = 1,
    Premium = 2,
    MyApps = 3,
}
/// NetRCU pp.50–54, Mobile Home pp.65–67 and AppToApp pp.72–73.
#[derive(Clone, Copy)]
pub enum Query<'a> {
    CurrentChannel,
    Channels,
    Ui,
    Volume,
    ScreenImage,
    ThreeD,
    Apps(Category, u16, u16),
    AppCount(Category),
    Icon(AppId<'a>, &'a str),
    AppIdByName(&'a str),
    Status(AppId<'a>),
}
fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(char::from(b))
        } else {
            out.push_str(&format!("%{b:02X}"))
        }
    }
    out
}
/// Fields from a single data row, retaining optional model-specific fields.
pub type Fields = BTreeMap<String, String>;
/// Query response types from pp.50–54,65–67,72–73.
#[derive(Debug, PartialEq, Eq)]
pub enum Data {
    Rows(Vec<Fields>),
    Volume {
        mute: bool,
        min: u32,
        max: u32,
        level: u32,
    },
    ThreeD(bool),
    TouchPad(bool),
    Image(Vec<u8>),
    Id(String),
    Status(Status),
    AppCount(u32),
}
/// AppToApp status strings, p.73.
#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    Inactive,
    Loading,
    Running,
    Background,
    Terminating,
}
fn document(bytes: &[u8]) -> Result<roxmltree::Document<'_>> {
    let d = roxmltree::Document::parse(std::str::from_utf8(bytes).map_err(|_| Bad)?)
        .map_err(|_| Bad)?;
    if !d.root_element().has_tag_name("envelope") {
        return Err(Bad);
    }
    Ok(d)
}
fn child<'a, 'b>(n: roxmltree::Node<'a, 'b>, key: &str) -> Result<roxmltree::Node<'a, 'b>> {
    n.children().find(|c| c.has_tag_name(key)).ok_or(Bad)
}
fn fields(n: roxmltree::Node) -> Result<Fields> {
    let mut out = Fields::new();
    for c in n.children().filter(|c| c.is_element()) {
        if c.children().any(|x| x.is_element())
            || out
                .insert(
                    c.tag_name().name().into(),
                    c.text().unwrap_or_default().into(),
                )
                .is_some()
        {
            return Err(Bad);
        }
    }
    Ok(out)
}
fn value<'a>(f: &'a Fields, k: &str) -> Result<&'a str> {
    f.get(k).map(String::as_str).ok_or(Bad)
}
fn field<T: std::str::FromStr>(f: &Fields, k: &str) -> Result<T> {
    value(f, k)?.parse().map_err(|_| Bad)
}
/// Verify an HTTP command, event, query or pairing result (pp.20–31).
pub fn acknowledge(status: u16) -> Result<()> {
    if status == 200 {
        Ok(())
    } else {
        Err(Error::NegativeAck)
    }
}
impl Query<'_> {
    /// Build the HTTP GET, including the p.66 all-apps sentinel (0,0).
    pub fn request(self) -> Result<Request> {
        let target = match self {
            Self::CurrentChannel => "cur_channel".into(),
            Self::Channels => "channel_list".into(),
            Self::Ui => "context_ui".into(),
            Self::Volume => "volume_info".into(),
            Self::ScreenImage => "screen_image".into(),
            Self::ThreeD => "is_3d".into(),
            Self::Apps(t, i, n) if (i == 0 && n == 0) || (i > 0 && i <= n && n <= 1024) => {
                format!("applist_get&type={}&index={i}&number={n}", t as u8)
            }
            Self::Apps(..) => return Err(Error::InvalidField("app range")),
            Self::AppCount(t) => format!("appnum_get&type={}", t as u8),
            Self::Icon(id, name) => format!("appicon_get&auid={}&appname={}", id.0, encode(name)),
            Self::AppIdByName(name) => {
                return Ok(get(format!("/udap/api/apptoapp/data/{}", encode(name))));
            }
            Self::Status(id) => return Ok(get(format!("/udap/api/apptoapp/data/{}/status", id.0))),
        };
        Ok(get(format!("/udap/api/data?target={target}")))
    }
    /// Parse the HTTP status and body per the corresponding query table.
    pub fn decode(self, status: u16, body: &[u8]) -> Result<Data> {
        acknowledge(status)?;
        let text = || std::str::from_utf8(body).map(str::trim).map_err(|_| Bad);
        let label = match self {
            Self::Status(_) => {
                return Ok(Data::Status(match text()? {
                    "NONE" => Status::Inactive,
                    "LOAD" => Status::Loading,
                    "RUN" => Status::Running,
                    "RUN_NF" => Status::Background,
                    "TERM" => Status::Terminating,
                    _ => return Err(Bad),
                }));
            }
            Self::AppIdByName(_) => return Ok(Data::Id(AppId::try_from(text()?)?.0.into())),
            Self::Icon(..) | Self::ScreenImage => return Ok(Data::Image(body.to_vec())),
            Self::Volume => "Volume Info",
            Self::ThreeD => "is3D",
            Self::Ui => "UI Mode",
            Self::Channels => "Channel List",
            Self::CurrentChannel => "Current Channel",
            Self::Apps(..) | Self::AppCount(_) => "App List",
        };
        let doc = document(body)?;
        let list = child(doc.root_element(), "dataList")?;
        if list.attribute("name") != Some(label) {
            return Err(Bad);
        }
        let rows = list
            .children()
            .filter(|n| n.has_tag_name("data"))
            .map(fields)
            .collect::<Result<Vec<_>>>()?;
        if matches!(self, Self::Channels | Self::Apps(..)) {
            return Ok(Data::Rows(rows));
        }
        let [f] = rows.as_slice() else {
            return Err(Bad);
        };
        Ok(match self {
            Self::Volume => {
                // UDAP p.54. The maximum comes from the host.
                let min = field(f, "minLevel")?;
                let max = field(f, "maxLevel")?;
                let level = field(f, "level")?;
                if min != 0 || !(min..=max).contains(&level) {
                    return Err(Bad);
                }
                Data::Volume {
                    mute: field(f, "mute")?,
                    min,
                    max,
                    level,
                }
            }
            Self::ThreeD => Data::ThreeD(field(f, "is3D")?),
            Self::Ui => Data::TouchPad(match value(f, "mode")? {
                "TouchPad" => true,
                "VolCh" => false,
                _ => return Err(Bad),
            }),
            Self::AppCount(_) => Data::AppCount(field(f, "number")?),
            _ => Data::Rows(rows),
        })
    }
}
/// The host advertises its own HTTP port, model and supported API names (pp.12–17).
#[derive(Debug)]
pub struct Description {
    pub model: String,
    pub port: u16,
    pub services: BTreeMap<String, BTreeMap<String, Vec<String>>>,
}
impl Description {
    /// Parse the XML obtained from the discovery location (p.14).
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let doc = document(bytes)?;
        let root = doc.root_element();
        let model = child(child(root, "device")?, "modelName")?
            .text()
            .ok_or(Bad)?
            .into();
        let port = child(root, "port")?
            .text()
            .ok_or(Bad)?
            .trim()
            .parse()
            .map_err(|_| Bad)?;
        let mut services = BTreeMap::new();
        for s in child(root, "serviceList")?
            .children()
            .filter(|n| n.has_tag_name("service"))
        {
            let mut apis = BTreeMap::new();
            for a in child(s, "apiList")?
                .children()
                .filter(|n| n.has_tag_name("api"))
            {
                let names = a
                    .children()
                    .filter(|n| n.has_tag_name("name"))
                    .filter_map(|n| n.text())
                    .map(|t| t.trim().into())
                    .collect();
                apis.insert(a.attribute("type").ok_or(Bad)?.into(), names);
            }
            services.insert(s.attribute("name").ok_or(Bad)?.into(), apis);
        }
        Ok(Self {
            model,
            port,
            services,
        })
    }
}
/// Incoming events on the controller callback (pp.22–23,46–50,57–58,64,71).
#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    Cursor(bool),
    Channel(Fields),
    ThreeD(bool),
    Keyboard { visible: bool, password: bool },
    Text { state: Edit, text: String },
    AppResult { execute: bool, result: AppResult },
    AppChange { added: bool, fields: Fields },
    Bye(u16),
    Update { new: Ipv4Addr, expired: Ipv4Addr },
    Message(String),
}
/// Mobilehome_App_Errstate detail (p.64).
#[derive(Debug, PartialEq, Eq)]
pub enum AppResult {
    Ok,
    Error,
    Busy,
}
impl Event {
    /// Decode one incoming POST path and payload. AppToApp messages use plain text.
    pub fn parse(path: &str, bytes: &[u8]) -> Result<Self> {
        if path == "/udap/api/apptoapp/event/0/send" {
            return Ok(Self::Message(
                std::str::from_utf8(bytes).map_err(|_| Bad)?.into(),
            ));
        }
        let doc = document(bytes)?;
        let api = child(doc.root_element(), "api")?;
        let f = fields(api)?;
        let name = value(&f, "name")?;
        if path == "/udap/api/pairing" && api.attribute("type") == Some("pairing") {
            return Ok(match name {
                "byebye" => Self::Bye(field(&f, "port")?),
                "update" => Self::Update {
                    new: field(&f, "value")?,
                    expired: field(&f, "expire")?,
                },
                _ => return Err(Error::Unsupported),
            });
        }
        if path != "/udap/api/event" || api.attribute("type") != Some("event") {
            return Err(Bad);
        }
        Ok(match name {
            "CursorVisible" => Self::Cursor(field(&f, "value")?),
            "ChannelChanged" => Self::Channel(f),
            "3DMode" => Self::ThreeD(field(&f, "value")?),
            "KeyboardVisible" => Self::Keyboard {
                visible: field(&f, "value")?,
                password: match value(&f, "mode")? {
                    "default" => false,
                    "password" => true,
                    _ => return Err(Bad),
                },
            },
            "TextEdited" => Self::Text {
                state: match value(&f, "state")? {
                    "EditStart" => Edit::Start,
                    "Editing" => Edit::Editing,
                    "EditEnd" => Edit::End,
                    _ => return Err(Bad),
                },
                text: value(&f, "value")?.into(),
            },
            "Mobilehome_App_Errstate" => Self::AppResult {
                execute: match value(&f, "action")? {
                    "Execute" => true,
                    "Terminate" => false,
                    _ => return Err(Bad),
                },
                result: match value(&f, "detail")? {
                    "OK" => AppResult::Ok,
                    "ERROR" => AppResult::Error,
                    "BUSY" => AppResult::Busy,
                    _ => return Err(Bad),
                },
            },
            "Mobilehome_App_Change" => Self::AppChange {
                added: match value(&f, "action")? {
                    "Add" => true,
                    "Delete" | "remove" => false,
                    _ => return Err(Bad),
                },
                fields: f,
            },
            _ => return Err(Error::Unsupported),
        })
    }
}

/// Broadcast delivery types from ChannelChanged and channel query tables (pp.48,51–52).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Terrestrial,
    Cable,
    Satellite,
}

/// Channel data common to channel_list and cur_channel (pp.51–52).
/// Keep the original row for display labels and program metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Channel<'a> {
    pub name: &'a str,
    pub delivery: Delivery,
    pub major: u32,
    pub minor: u32,
    pub source_index: u32,
    pub physical: u32,
}
impl<'a> TryFrom<&'a Fields> for Channel<'a> {
    type Error = Error;
    fn try_from(row: &'a Fields) -> Result<Self> {
        Ok(Self {
            name: value(row, "chname")?,
            delivery: match value(row, "chtype")? {
                "terrestrial" => Delivery::Terrestrial,
                "cable" => Delivery::Cable,
                "satellite" => Delivery::Satellite,
                _ => return Err(Bad),
            },
            major: field(row, "major")?,
            minor: field(row, "minor")?,
            source_index: field(row, "sourceIndex")?,
            physical: field(row, "physicalNum")?,
        })
    }
}
impl Channel<'_> {
    /// Build HandleChannelChange using all four physical tuning fields (p.45).
    pub fn tune(&self) -> Command<'static> {
        Command::Channel {
            major: self.major,
            minor: self.minor,
            source_index: self.source_index,
            physical: self.physical,
        }
    }
}

/// A Mobile Home app list row (pp.65–66).
pub struct App<'a> {
    pub id: AppId<'a>,
    pub name: &'a str,
    pub category: Category,
    pub content_id: &'a str,
    pub adult: bool,
    pub icon_name: &'a str,
}
impl<'a> TryFrom<&'a Fields> for App<'a> {
    type Error = Error;
    fn try_from(row: &'a Fields) -> Result<Self> {
        Ok(Self {
            id: AppId::try_from(value(row, "auid")?).map_err(|_| Bad)?,
            name: value(row, "name")?,
            category: match value(row, "type")? {
                "2" => Category::Premium,
                "3" => Category::MyApps,
                _ => return Err(Bad),
            },
            content_id: value(row, "cpid")?,
            adult: field(row, "adult")?,
            icon_name: value(row, "icon_name")?,
        })
    }
}
impl<'a> App<'a> {
    /// Request its icon by ID and application name (p.67).
    pub fn icon(&self) -> Query<'a> {
        Query::Icon(self.id, self.name)
    }
    /// Execute with the content identifier from the list (p.62).
    pub fn execute(&self) -> Command<'a> {
        Command::Execute(self.id, self.name, self.content_id)
    }
    /// Terminate the listed application (p.63).
    pub fn terminate(&self) -> Command<'a> {
        Command::Terminate(self.id, self.name)
    }
}

/// Source names and type values in ChannelChanged (UDAP pp.47–48).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Antenna,
    Hdmi(u32),
    Component(u32),
    Composite(u32),
    Rgb,
}
impl TryFrom<&Fields> for Input {
    type Error = Error;
    fn try_from(row: &Fields) -> Result<Self> {
        let name = value(row, "inputSourceName")?;
        match (value(row, "inputSourceType")?, name) {
            ("0", "Antenna") => Ok(Self::Antenna),
            ("2", "RGB") => Ok(Self::Rgb),
            ("1", _) => {
                for (prefix, make) in [
                    ("HDMI", Self::Hdmi as fn(u32) -> Self),
                    ("Composite", Self::Composite),
                    ("Component", Self::Component),
                ] {
                    if let Some(s) = name.strip_prefix(prefix) {
                        if !s.bytes().all(|b| b.is_ascii_digit()) {
                            return Err(Bad);
                        }
                        return s.parse().map(make).map_err(|_| Bad);
                    }
                }
                Err(Bad)
            }
            _ => Err(Bad),
        }
    }
}
