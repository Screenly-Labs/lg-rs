// Wired network staging (sn 80/81/82), included by signage profiles.
// Expects `variable::*`, `Ipv4Addr`, `MAX_ID` and `source!` in scope.
#[doc=concat!("Stage IP mode (sn 80). ",source!(),", Network Settings.")]
pub fn stage_ip(mode: IpMode) -> Request<IpMode> {
    Request::new("sn 80", mode.encode(), IpMode::parse, true, MAX_ID)
}
#[doc=concat!("Read staged IP mode (sn 80). ",source!(),", Network Settings.")]
pub fn staged_ip() -> Request<IpMode> {
    Request::new("sn 80", "FF".into(), IpMode::parse, false, MAX_ID)
}
#[doc=concat!("Stage DNS (sn 81). ",source!(),", Network Settings.")]
pub fn stage_dns(address: Ipv4Addr) -> Request<Ipv4Addr> {
    Request::new("sn 81", ip(address), parse_ip, true, MAX_ID)
}
#[doc=concat!("Read staged DNS (sn 81). ",source!(),", Network Settings.")]
pub fn staged_dns() -> Request<Ipv4Addr> {
    Request::new("sn 81", "FF".into(), parse_ip, false, MAX_ID)
}
#[doc=concat!("Read current wired settings (sn 82). ",source!(),", Network Settings. The guide does not specify field separators, so the ASCII body is preserved.")]
pub fn current_network() -> Request<String> {
    Request::new("sn 82", "FF".into(), text, false, MAX_ID)
}
#[doc=concat!("Current IP, mask, gateway and DNS (sn 82 FF). ",source!(),", Network Settings. Accepts packed or space-separated 12-digit fields. LG leaves the separator unspecified. Use current_network for other layouts.")]
pub fn wired_network() -> Request<WiredNetwork> {
    Request::new("sn 82", "FF".into(), WiredNetwork::parse, false, MAX_ID)
}
