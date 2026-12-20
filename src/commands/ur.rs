//! [LG UR567H/577H MFL71855102](https://inquirecontent2.ingrammicro.com/User-Manual/1072743907.pdf), External Control Device Setup.
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG UR567H/577H MFL71855102, External Control Device Setup"
    };
}
framing!(9600, false, "", "");
records! {
    30 rw Power "ka" "FF" { value: 0x00..=0x01 } "01";
    30 rw Aspect "kc" "FF" {value:1|2|6|9} "09";
    30 rw ScreenMute "kd" "FF" { value: 0x00..=0x01|0x10 } "01";
    30 rw AudioEnabled "ke" "FF" { value: 0x00..=0x01 } "01";
    30 rw Volume "kf" "FF" { value: 0x00..=0x64 } "64";
    31 rw Contrast "kg" "FF" { value: 0x00..=0x64 } "64";
    31 rw Brightness "kh" "FF" { value: 0x00..=0x64 } "64";
    31 rw Color "ki" "FF" { value: 0x00..=0x64 } "64";
    31 rw Tint "kj" "FF" { value: 0x00..=0x64 } "64";
    31 rw Sharpness "kk" "FF" { value: 0x00..=0x32 } "32";
    31 rw Osd "kl" "FF" { value: 0x00..=0x01 } "01";
    31 rw RemoteLock "km" "FF" { value: 0x00..=0x01 } "01";
    32 rw Balance "kt" "FF" { value: 0x00..=0x64 } "64";
    32 rw ColorTemperature "xu" "FF" { value: 0x00..=0x64 } "64";
    32 rw EnergySaving "jq" "FF" {value:0..=4} "04";
    32 wo Equalizer "jv" "FF" { value: 0x00..=0x14|0x20..=0x34|0x40..=0x54|0x60..=0x74|0x80..=0x94 } "14";
    32 wo AutoConfigure "ju" "FF" { value: 0x01 } "01";
    33 rw ChannelAdd "mb" "FF" { value: 0x00..=0x01 } "01";
    33 rw Backlight "mg" "FF" { value: 0x00..=0x64 } "64";
    33 wo Tune "ma" "FF" { high: 0x00..=0x27, low: 0x00..=0xFF, source: 0x00|0x10|0x20|0x40|0x50|0x80|0x90|0xA0 } "03 E8 40" where |v:&Tune| u16::from_be_bytes([v.high,v.low])<=9999;
    34 rw Input "xb" "FF" { value: 0x00..=0x03|0x10..=0x13|0x20..=0x23|0x40..=0x43|0x60..=0x63|0x90..=0x93 } "03";
    35 rw FailOver "mi" "FF" { value: 0x00..=0x02 } "02";
    25 wo Key "mc" "FF" {code:0x10..=0x19|0x00|0x01|0x02|0x03|0x06|0x07|0x08|0x09|0x0B|0x0C|0x0E|0x1A|0x28|0x39|0x40|0x41|0x43|0x44|0x4C|0x5B|0x60|0x61|0x63|0x71|0x72|0x7C|0x7E|0x8E|0x8F|0x91|0xAA|0xAB|0xB0|0xB1|0xBA|0xC0|0xC1|0xC2|0xC3|0xDC} "08";
    35 wo Play "sn A8" "FF" {value:1} "01";
}
/// Fail Over Input Select, LG UR567H/577H MFL71855102 pp.34–35.
pub fn priorities(inputs: &[u8]) -> Result<Request<Vec<u8>>> {
    if inputs.is_empty() || !inputs.iter().all(|v| matches!(v,0x20..=0x22|0x90..=0x93)) {
        return Err(Error::InvalidField("priority input"));
    }
    Ok(Request::new(
        "mj",
        pack(inputs, " "),
        variable::list,
        true,
        MAX_ID,
    ))
}

/// Channel Block/Unblock (md), LG MFL71855102 p.34.
/// The acknowledgement stops after the minor number, omitting source and flag.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct BlockAtsc {
    pub physical: u8,
    pub major: u16,
    pub minor: u16,
    pub source: u8,
    pub block: bool,
}
/// Five returned fields in the md diagram on p.34.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct BlockReply {
    pub physical: u8,
    pub major: u16,
    pub minor: u16,
}
impl BlockAtsc {
    /// Encode the p.34 seven-byte request and decode its shorter ACK.
    pub fn write(self) -> Result<Request<BlockReply>> {
        if self.major > 9999 || !matches!(self.source, 2 | 6 | 11) {
            return Err(Error::InvalidField("channel"));
        }
        let [a, b] = self.major.to_be_bytes();
        let [c, d] = self.minor.to_be_bytes();
        Ok(Request::new(
            "md",
            pack(
                &[self.physical, a, b, c, d, self.source, self.block as u8],
                " ",
            ),
            |s| {
                let [physical, a, b, c, d] = unpack(s)?;
                let major = u16::from_be_bytes([a, b]);
                if major > 9999 {
                    return Err(Error::InvalidReply);
                }
                Ok(BlockReply {
                    physical,
                    major,
                    minor: u16::from_be_bytes([c, d]),
                })
            },
            false,
            MAX_ID,
        ))
    }
}
#[test]
fn short_reply() {
    // MFL71855102 p.34, Cable DTV 18-2 example and ACK diagram.
    let r = BlockAtsc {
        physical: 18,
        major: 18,
        minor: 2,
        source: 6,
        block: true,
    }
    .write()
    .unwrap();
    assert_eq!(r.encode(1).unwrap(), b"md 01 12 00 12 00 02 06 01\r");
    assert_eq!(
        r.decode(1, b"d 01 OK1200120002x").unwrap(),
        BlockReply {
            physical: 18,
            major: 18,
            minor: 2
        }
    );
}
