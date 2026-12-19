# lg-rs

Synchronous Rust control for LG displays over RS-232C. Read and set power (`ka`), input (`xb`), volume (`kf`, 0–100) and screen mute (`kd`, picture blanking).

```rust,no_run
# #[cfg(feature = "serial")]
# fn main() -> lg_rs::Result<()> {
use lg_rs::{Input, Monitor, PowerState};
use std::time::Duration;

let mut tv = Monitor::open("/dev/ttyUSB0", Duration::from_secs(2), 1)?;
if tv.power_status_read()? == PowerState::On {
    tv.set_input(Input::HDMI1)?;
    tv.set_volume(25)?;
}
# Ok(())
# }
# #[cfg(not(feature = "serial"))]
# fn main() {}
```

Pass the decimal Set ID from the display menu (1–99). The library encodes it in hexadecimal and requires a reply, so broadcast ID 0 is excluded. Use `Input(code)` for model-specific input codes. FF is reserved for queries.

## Connecting a display

Check the model's **External Control Device Setup** manual and [LG's RS-232 guide](https://www.lg.com/ca_en/support/product-support/troubleshoot/help-library/cs-CT52001643-20153058982994/) for pinout and command support. Use a crossed cable for native DE-9 or the corresponding phone jack adapter. The serial backend uses 9600 baud, 8N1, no flow control.

**Standby**. Native RS-232C can answer `ka` while the display is off. On USB-only models the TV may require a separately purchased PL2303 converter and may stop responding over USB in standby. Test power-on from standby on the actual model before relying on remote wake. A timeout leaves power state unknown.

## Custom transports

Disable default features to omit the serial backend. Pass any blocking `Read + Write` stream to `Monitor::new(stream, id)`. Set finite I/O timeouts on the stream. Each call writes one CR-terminated command and reads one acknowledgement ending in `x`. After an incomplete or malformed response, clear stale bytes or reopen the connection before retrying. See `tests/control.rs` for a hardware-free example.

Run `cargo test --locked` and `cargo test --locked --no-default-features` to exercise both configurations.
