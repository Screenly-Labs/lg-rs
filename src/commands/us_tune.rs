// Included by the 2006–2009 US TV profiles. The source macro names the manual.
/// Tune the main or sub picture to a physical, major and minor channel (ma).
/// Attribute bits 3–0 select NTSC air or cable, or ATSC air, standard, HRC,
/// IRC or automatic cable (0–6). Bit 4 is 0, bit 5 skips the physical
/// channel, bit 6 selects a one-part number and bit 7 the sub picture. The
/// acknowledgement returns the first five data bytes without the attribute.
#[doc=concat!(source!(),", Channel Tuning.")]
pub fn tune(
    physical: u8,
    major: u16,
    minor: u16,
    attribute: u8,
) -> Result<Request<(u8, u16, u16)>> {
    if attribute & 0x1f > 6 {
        return Err(Error::InvalidField("channel attribute"));
    }
    let [a, b] = major.to_be_bytes();
    let [c, d] = minor.to_be_bytes();
    Ok(Request::new(
        "ma",
        pack(&[physical, a, b, c, d, attribute], " "),
        |s| {
            let [p, a, b, c, d] = unpack(s)?;
            Ok((p, u16::from_be_bytes([a, b]), u16::from_be_bytes([c, d])))
        },
        false,
        MAX_ID,
    )
    .profile(BAUD, UNSUPPORTED, false, false)
    .command_echo(COMMAND_ECHO))
}
