// Seven-entry schedules in the 2014–2016 monitor signage owner’s manuals.
// Their acknowledgement lists Data1–Data3 for timers and Data1–Data2 for the
// schedule input without defining the read reply further.
use super::{Delete, Slot};
macro_rules! seven_timer {
    ($timer:ident,$read:ident,$delete:ident) => {
        #[doc=concat!(stringify!($timer)," read (F1–F7 FF FF). ",source!(),", On/Off Timer section. Expects the three acknowledgement fields as repeat, hour and minute. A reply that echoes the index is rejected.")]
        pub fn $read(slot: Slot) -> Result<Request<$timer>> {
            Ok(Request::new(
                $timer::CODE,
                format!("F{} FF FF", slot.index(7)?),
                $timer::parse,
                false,
                MAX_ID,
            ))
        }
        #[doc=concat!(stringify!($timer)," deletion (E0–E7 FF FF). ",source!(),", On/Off Timer section.")]
        pub fn $delete(target: Delete) -> Result<Request<()>> {
            Ok(Request::new(
                $timer::CODE,
                format!("{:02X} FF FF", target.code(7)?),
                |_| Ok(()),
                true,
                MAX_ID,
            ))
        }
    };
}
seven_timer!(TimerOn, timer_on_at, delete_timer_on);
seven_timer!(TimerOff, timer_off_at, delete_timer_off);
#[doc=concat!("Scheduled input read (fu F1–F7 FF). ",source!(),", On Timer Input section. The manual names Data1 and Data2 without defining them, so the raw bytes are returned.")]
pub fn timer_input_at(slot: Slot) -> Result<Request<Vec<u8>>> {
    Ok(Request::new(
        "fu",
        format!("F{} FF", slot.index(7)?),
        variable::list,
        false,
        MAX_ID,
    ))
}
