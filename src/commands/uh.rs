//! LG 65UH5J-H User Guide pp.86–115. Shared signage commands retain their
//! webOS 4 LED documentation. This module overrides the different ranges.
pub use super::led::*;
use super::*;
use super::{Delete, Slot};
const MAX_ID: u16 = 1000;
macro_rules! source {
    () => {
        "LG 65UH5J-H User Guide"
    };
}
framing!(9600, false, "", "");
records! {
    92 rw Input "xb" "FF" {value:0x20|0x40|0x60|0x70|0x80|0x90..=0x92|0x95..=0x99|0xA0..=0xA2|0xA5..=0xA9|0xC0..=0xC3|0xD0..=0xD3|0xE0..=0xE3} "C1";
    95 rw Language "fi" "FF" {value:0..=0x15} "15";
    107 rw ScreenShareLock "sn A0" "FF" {value:0..=2} "02";
    115 rw QuickStart "sn 0E" "FF" {value:0..=1} "01";
}
/// Timer capacity differs by model. LG 65UH5J-H pp.110–111.
#[derive(Clone, Copy)]
pub enum Capacity {
    Sixteen,
    TwentyOne,
}
impl Capacity {
    fn index(self, slot: Slot, read: bool) -> Result<u8> {
        let n = slot.index(match self {
            Self::Sixteen => 16,
            Self::TwentyOne => 21,
        })?;
        Ok(match (read, n <= 15) {
            (true, true) => 0xf0 + n,
            (true, false) => 0xa0 + (n - 15),
            (false, true) => 0xe0 + n,
            (false, false) => 0xb0 + (n - 15),
        })
    }
}
macro_rules! timers {
    ($ty:ident,$read:ident,$delete:ident) => {
        #[doc=concat!("Read ",stringify!($ty),". LG 65UH5J-H User Guide pp.110–111.")]
        pub fn $read(capacity: Capacity, slot: Slot) -> Result<Request<$ty>> {
            Ok(Request::new(
                $ty::CODE,
                format!("{:02X} FF FF", capacity.index(slot, true)?),
                $ty::parse,
                false,
                MAX_ID,
            ))
        }
        #[doc=concat!("Delete ",stringify!($ty),". LG 65UH5J-H User Guide pp.110–111.")]
        pub fn $delete(capacity: Capacity, target: Delete) -> Result<Request<()>> {
            let code = match target {
                Delete::All => 0xe0,
                Delete::One(slot) => capacity.index(slot, false)?,
            };
            Ok(Request::new(
                $ty::CODE,
                format!("{code:02X} FF FF"),
                |_| Ok(()),
                true,
                MAX_ID,
            ))
        }
    };
}
timers!(TimerOn, timer_on_at, delete_timer_on);
timers!(TimerOff, timer_off_at, delete_timer_off);
