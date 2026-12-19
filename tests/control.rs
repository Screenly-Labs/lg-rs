// LG LK59 MFL70380002, External Control Device Setup pp.6–11.
// NG03 and malformed frames exercise error handling, not device-specific meanings.
use lg_rs::*;
use std::io::{self, Read, Write};

#[derive(Default)]
struct Fake {
    replies: &'static [u8],
    requests: Vec<u8>,
}
impl Read for Fake {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        self.replies.read(b)
    }
}
impl Write for Fake {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.requests.write(&b[..b.len().min(2)])
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
fn display(replies: &'static [u8]) -> Monitor<Fake> {
    Monitor::new(
        Fake {
            replies,
            ..Default::default()
        },
        10,
    )
    .unwrap()
}
#[test]
fn commands() {
    let mut m = display(
        b"a 0a OK00xa 0A OK01xb 0A OK90xb 0A OK91xf 0A OK2axf 0A OK64xd 0A OK00xd 0A OK01x",
    );
    assert_eq!(m.power_status_read().unwrap(), PowerState::Off);
    m.set_power(PowerState::On).unwrap();
    assert_eq!(m.input().unwrap(), Input::HDMI1);
    m.set_input(Input::HDMI2).unwrap();
    assert_eq!(m.volume().unwrap(), 42);
    m.set_volume(100).unwrap();
    assert!(!m.screen_muted().unwrap());
    m.set_screen_muted(true).unwrap();
    assert_eq!(
        m.into_inner().requests,
        b"ka 0A FF\rka 0A 01\rxb 0A FF\rxb 0A 91\rkf 0A FF\rkf 0A 64\rkd 0A FF\rkd 0A 01\r"
    );
}
#[test]
fn invalid_arguments() {
    for id in [0, 100] {
        assert!(matches!(
            Monitor::new(Fake::default(), id),
            Err(Error::InvalidId)
        ))
    }
    let mut m = display(b"");
    assert!(m.set_volume(101).is_err());
    assert!(m.set_input(Input(255)).is_err());
    assert!(m.into_inner().requests.is_empty());
}
#[test]
fn reply_errors() {
    for reply in [
        b"a 01 OK01x",
        b"b 0A OK01x",
        b"a 0A OK02x",
        b"a 0A OK+1x",
        b"a 0A OK01!",
        b"a 0A XX01x",
    ] {
        assert!(matches!(
            display(reply).power_status_read(),
            Err(Error::InvalidReply)
        ));
    }
    assert!(matches!(
        display(b"a 0A NG03x").power_status_read(),
        Err(Error::Rejected(3))
    ));
    assert!(matches!(
        display(b"a 0A OK00x").set_power(PowerState::On),
        Err(Error::InvalidReply)
    ));
    assert!(matches!(
        display(b"a 0A").power_status_read(),
        Err(Error::Io(_))
    ));
}
