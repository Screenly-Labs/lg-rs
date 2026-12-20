//! Transport-independent LG frames. See the plasma, TV and signage protocol
//! sections linked in the crate coverage table.
use crate::{Error, Monitor, Result, Transport};

/// A validated transaction. The type parameter is the decoded acknowledgement.
/// Applications with a packet transport can use encode and decode separately.
pub struct Request<R> {
    code: &'static str,
    data: String,
    decode: fn(&str) -> Result<R>,
    echo: bool,
    max_id: u16,
    limit: usize,
    baud: u32,
    unsupported_code: bool,
    omit_address: bool,
    fixed_address: bool,
    command_echo: bool,
}
impl<R> Request<R> {
    pub(crate) fn new(
        code: &'static str,
        data: String,
        decode: fn(&str) -> Result<R>,
        echo: bool,
        max_id: u16,
    ) -> Self {
        Self {
            code,
            data,
            decode,
            echo,
            max_id,
            limit: 4096,
            baud: 9600,
            unsupported_code: false,
            omit_address: false,
            fixed_address: false,
            command_echo: false,
        }
    }
    pub(crate) fn profile(
        mut self,
        baud: u32,
        unsupported_code: bool,
        omit_address: bool,
        fixed_address: bool,
    ) -> Self {
        self.baud = baud;
        self.unsupported_code = unsupported_code;
        self.omit_address = omit_address;
        self.fixed_address = fixed_address;
        self
    }
    /// Accept the command echo and CR LF separators that some 2007–2009
    /// US TV manuals document before and after the acknowledgement.
    pub(crate) fn command_echo(mut self, on: bool) -> Self {
        self.command_echo = on;
        self
    }
    /// Whether the selected profile documents a command echo before the ACK.
    pub fn echoes_command(&self) -> bool {
        self.command_echo
    }
    /// The documented echo of this request, without the carriage return.
    fn echo_text(&self, id: u16) -> Result<String> {
        let mut packet = self.encode(id)?;
        packet.pop();
        String::from_utf8(packet).map_err(|_| Error::InvalidReply)
    }
    fn legacy(&self) -> bool {
        self.code.len() == 1
    }
    /// Serial bit rate from the selected profile. All profiles use 8N1.
    pub fn baud(&self) -> u32 {
        self.baud
    }
    /// Encode the complete ASCII request, including the carriage return.
    pub fn encode(&self, id: u16) -> Result<Vec<u8>> {
        if !(1..=self.max_id).contains(&id) {
            return Err(Error::InvalidId);
        }
        let (op, sub) = self.code.split_once(' ').unwrap_or((self.code, ""));
        let mut text = if self.legacy() {
            format!("{op} {id} ")
        } else {
            format!("{op} {id:02X} ")
        };
        if !sub.is_empty() {
            text.push_str(sub);
            text.push(' ');
        }
        text.push_str(&self.data);
        text.push('\r');
        Ok(text.into_bytes())
    }
    /// Validate the address, operation, acknowledgement and returned data.
    pub fn decode(&self, id: u16, frame: &[u8]) -> Result<R> {
        use Error::InvalidReply as Bad;
        if !(1..=self.max_id).contains(&id) {
            return Err(Error::InvalidId);
        }
        if !frame.is_ascii() {
            return Err(Bad);
        }
        let mut frame = std::str::from_utf8(frame)
            .map_err(|_| Bad)?
            .strip_suffix('x')
            .ok_or(Bad)?;
        if self.command_echo {
            // Echo, CR and LF precede the ACK. A CR LF left after the
            // previous ACK may also arrive first. Data can be lowercase.
            let echo = self.echo_text(id)?;
            frame = frame.trim_start_matches(['\r', '\n']);
            if frame
                .get(..echo.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(&echo))
            {
                frame = frame[echo.len()..].trim_start_matches(['\r', '\n']);
            }
            // The worked example prints a space after OK/NG and before x.
            frame = frame.strip_suffix(' ').unwrap_or(frame);
        }
        let spaced;
        let mut body = if self.legacy() {
            let ack = frame.strip_prefix(&format!("{id}:")).ok_or(Bad)?;
            if ack == "NG" {
                return Err(Error::NegativeAck);
            }
            ack.strip_prefix("OKx").ok_or(Bad)?
        } else {
            let (op, tail) = frame.split_once(' ').ok_or(Bad)?;
            let address_id = if self.fixed_address { 0 } else { id };
            let (address, ack) = if self.omit_address {
                ("", tail)
            } else {
                tail.split_once(' ').ok_or(Bad)?
            };
            if op != &self.code[1..2]
                || (!self.omit_address
                    && !address.eq_ignore_ascii_case(&format!("{address_id:02X}")))
            {
                return Err(Bad);
            }
            let ack = if self.command_echo
                && let Some(rest) = ack
                    .strip_prefix("OK ")
                    .map(|r| ("OK", r))
                    .or_else(|| ack.strip_prefix("NG ").map(|r| ("NG", r)))
            {
                spaced = format!("{}{}", rest.0, rest.1);
                spaced.as_str()
            } else {
                ack
            };
            if let Some(reason) = ack.strip_prefix("NG") {
                if reason.is_empty() {
                    return Err(Error::NegativeAck);
                }
                let code = byte(reason)?;
                return Err(if self.unsupported_code && code == 2 {
                    Error::Unsupported
                } else {
                    Error::Rejected(code)
                });
            }
            let mut data = ack.strip_prefix("OK").ok_or(Bad)?;
            if let Some((_, sub)) = self.code.split_once(' ') {
                // webOS 2.0/3.0 and SM5 print `OK 16 01` for some selector
                // ACKs (sn 16, sn 1A). Accept that spacing as well as the
                // packed form the other diagrams use.
                let spaced = data.starts_with(' ');
                data = data.strip_prefix(' ').unwrap_or(data);
                if !data
                    .get(..2)
                    .is_some_and(|prefix| prefix.eq_ignore_ascii_case(sub))
                {
                    return Err(Bad);
                }
                data = &data[2..];
                if spaced {
                    data = data.strip_prefix(' ').unwrap_or(data);
                }
            }
            data
        };
        if matches!(self.code, "xc" | "sn A7" | "sn A8") {
            body = body.strip_prefix(' ').unwrap_or(body)
        }
        if matches!(self.code, "sn 9A" | "sn 9B")
            && self.data.starts_with('F')
            && self.data.ends_with(" FF")
            && !body
                .get(..2)
                .is_some_and(|v| v.eq_ignore_ascii_case(&self.data[..2]))
        {
            return Err(Bad);
        }
        let normalized;
        if matches!(self.code, "sn A7" | "ma") && body.contains(' ') {
            normalized = body.replace(' ', "");
            body = &normalized;
        }
        if self.echo && !body.eq_ignore_ascii_case(&self.data.replace(' ', "")) {
            return Err(Bad);
        }
        (self.decode)(body)
    }
}

impl<T: Transport> Monitor<T> {
    /// Address a display, including extended signage IDs through 1000.
    /// Requests enforce their own profile limits before writing.
    pub fn addressed(transport: T, id: u16) -> Result<Self> {
        if !(1..=1000).contains(&id) {
            return Err(Error::InvalidId);
        }
        Ok(Self { transport, id })
    }
    /// Send one request. A bounded read also handles ACKs beginning with
    /// command letter x and the older two-terminator plasma response.
    pub fn execute<R>(&mut self, request: Request<R>) -> Result<R> {
        let packet = request.encode(self.id)?;
        self.transport.write_all(&packet)?;
        self.transport.flush()?;
        let echo = if request.command_echo {
            request.echo_text(self.id)?.into_bytes()
        } else {
            Vec::new()
        };
        let mut frame = Vec::new();
        for _ in 0..request.limit {
            let mut b = [0];
            self.transport.read_exact(&mut b)?;
            if request.command_echo && frame.is_empty() && matches!(b[0], b'\r' | b'\n') {
                continue;
            }
            frame.push(b[0]);
            // An x inside the echoed command (for example xb) is not a terminator.
            let in_echo =
                frame.len() <= echo.len() && frame.eq_ignore_ascii_case(&echo[..frame.len()]);
            if b[0] == b'x'
                && frame.len() > 1
                && !in_echo
                && !(request.legacy() && frame.ends_with(b":OKx"))
            {
                return request.decode(self.id, &frame);
            }
        }
        Err(Error::InvalidReply)
    }
}

pub(crate) fn byte(s: &str) -> Result<u8> {
    if s.len() != 2 || !s.bytes().all(|v| v.is_ascii_hexdigit()) {
        return Err(Error::InvalidReply);
    }
    u8::from_str_radix(s, 16).map_err(|_| Error::InvalidReply)
}
pub(crate) fn single(code: &'static str, value: u8) -> Request<u8> {
    Request {
        limit: 10,
        ..Request::new(code, format!("{value:02X}"), byte, false, 99)
    }
}
