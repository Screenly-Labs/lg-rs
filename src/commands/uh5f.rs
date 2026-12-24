//! [LG Digital Signage webOS 4.1 owner's manual, 43–65UH5F/UH7F and 43–65UM3F/UM3DF](https://cdn.cs.1worldsync.com/1b/ee/1beec5bd-9529-4663-a22e-1e270cfd072a.pdf),
//! commands 01–111 on printed pp.58–88. The command set, framing and
//! ranges match the webOS 4.0 LED guide except for the records below, so
//! the other operations are re-exported from `led`. The 4.1 manual has no
//! Quiet Mode (`sn C7`) and lists no SDI inputs.
pub use super::led::*;
use super::*;
const MAX_ID: u16 = 1000;
macro_rules! source {
    () => {
        "LG Digital Signage webOS 4.1 owner's manual (UH5F/UM3F)"
    };
}
framing!(9600, false, "", "");
records! {
    64 rw Input "xb" "FF" { value: 0x20|0x40|0x60|0x70|0x80|0x90..=0x92|0x95..=0x99|0xA0..=0xA2|0xA5..=0xA9|0xC0..=0xC3|0xD0..=0xD3|0xE0..=0xE3 } "C3";
    71 rw Dpm "fj" "FF" { value: 0x00|0x04..=0x07 } "07";
    73 rw Ism "jp" "FF" { value: 0x04|0x08|0x90..=0x91 } "91";
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn narrower_than_led() {
        // SDI inputs, DPM 02 and ISM 02 are LED-only.
        assert!(Input { value: 0xF0 }.write().is_err());
        assert!(led::Input { value: 0xF0 }.write().is_ok());
        assert!(Dpm { value: 0x02 }.write().is_err());
        assert!(Ism { value: 0x02 }.write().is_err());
        assert_eq!(
            Input { value: 0xD1 }.write().unwrap().encode(1).unwrap(),
            b"xb 01 D1\r"
        );
        assert_eq!(
            Ism { value: 0x04 }.write().unwrap().encode(1000).unwrap(),
            b"jp 3E8 04\r"
        );
        // Re-exported LED operations keep working.
        assert_eq!(
            PmMode { value: 0x05 }.write().unwrap().encode(1).unwrap(),
            b"sn 01 0C 05\r"
        );
        assert_eq!(RECORDS.len(), 3);
    }
}
