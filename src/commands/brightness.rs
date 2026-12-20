// Six-entry brightness schedule (ss), included by signage profiles.
// Expects a `BrightnessSchedule` record, `variable::*` and `MAX_ID` in scope.
#[doc=concat!("Read one brightness entry (ss). ",source!(),", brightness schedule section.")]
pub fn brightness_at(slot: Slot) -> Result<Request<BrightnessSchedule>> {
    Ok(Request::new(
        "ss",
        format!("F{} FF FF", slot.index(6)?),
        BrightnessSchedule::parse,
        false,
        MAX_ID,
    ))
}
#[doc=concat!("Read brightness schedule list (ss). ",source!(),", brightness schedule section.")]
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
#[doc=concat!("Remove brightness schedules (ss). ",source!(),", brightness schedule section.")]
pub fn delete_brightness(target: Delete) -> Result<Request<()>> {
    Ok(Request::new(
        "ss",
        format!("{:02X} FF FF", target.code(6)?),
        |_| Ok(()),
        true,
        MAX_ID,
    ))
}
