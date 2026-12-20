// Fail-over priority list whose last entry must be a storage source,
// included by webOS 2.0/3.0 and SM5 profiles. Expects `priority_port`.
#[doc=concat!("Fail-over input priority (mj). ",source!(),", Fail Over Input Select. Select manual mode with FailOver first. `inputs` are priorities 1 to N-1. `storage` is the mandatory last entry: E0 internal memory, E1 USB or E2 SD card.")]
pub fn priorities(inputs: &[u8], storage: u8) -> Result<Request<Vec<u8>>> {
    if inputs.is_empty() || !inputs.iter().copied().all(priority_port) {
        return Err(Error::InvalidField("priority input"));
    }
    if !matches!(storage, 0xe0..=0xe2) {
        return Err(Error::InvalidField("storage"));
    }
    let mut ports = inputs.to_vec();
    ports.push(storage);
    Ok(Request::new("mj", pack(&ports, " "), list, true, MAX_ID))
}
