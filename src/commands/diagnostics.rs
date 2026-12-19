// Included by Monitor Signage owner’s manual profiles.
#[doc=concat!("Serial number (fy), ",source!(),", Controlling the Multiple Product, Serial No.")]
pub fn serial_number() -> Request<String> {
    Request::new("fy", "FF".into(), variable::text, false, MAX_ID)
}
#[doc=concat!("Software version (fz), ",source!(),", Controlling the Multiple Product, S/W Version.")]
pub fn software_version() -> Request<String> {
    Request::new("fz", "FF".into(), variable::text, false, MAX_ID)
}
#[doc=concat!("Elapsed hours (dl), ",source!(),", Controlling the Multiple Product, Elapsed Time Return.")]
pub fn elapsed() -> Request<u64> {
    Request::new("dl", "FF".into(), variable::number, false, MAX_ID)
}
