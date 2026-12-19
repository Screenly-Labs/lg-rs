// Four-entry M-series schedule or seven-entry WS schedule.
use super::{Delete, Slot};
macro_rules! indexed_timer {
    ($timer:ident,$read:ident,$delete:ident) => {
        #[doc=concat!(stringify!($timer)," read. ",source!(),", On/Off Timer section.")]
        pub fn $read(slot: Slot) -> Result<Request<$timer>> {
            let data = format!("F{} FF FF", slot.index(SLOTS)?);
            Ok(Request::new(
                $timer::CODE,
                data,
                |s| {
                    let entry = if SLOTS == 7 {
                        s.get(2..).ok_or(Error::InvalidReply)?
                    } else {
                        s
                    };
                    $timer::parse(entry)
                },
                false,
                MAX_ID,
            ))
        }
        #[doc=concat!(stringify!($timer)," deletion. ",source!(),", On/Off Timer section.")]
        pub fn $delete(target: Delete) -> Result<Request<()>> {
            Ok(Request::new(
                $timer::CODE,
                format!("{:02X} FF FF", target.code(SLOTS)?),
                |_| Ok(()),
                true,
                MAX_ID,
            ))
        }
    };
}
indexed_timer!(TimerOn, timer_on_at, delete_timer_on);
indexed_timer!(TimerOff, timer_off_at, delete_timer_off);
#[doc=concat!("Scheduled input (fu). ",source!(),", On Timer Input section.")]
pub fn timer_input_at(slot: Slot) -> Result<Request<TimerInput>> {
    Ok(Request::new(
        "fu",
        format!("F{} FF", slot.index(SLOTS)?),
        |s| {
            TimerInput::parse(if SLOTS == 7 {
                s.get(2..).ok_or(Error::InvalidReply)?
            } else {
                s
            })
        },
        false,
        MAX_ID,
    ))
}
