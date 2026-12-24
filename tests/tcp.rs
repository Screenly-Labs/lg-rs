// Set-ID frames over the network control service, against a local listener.
use lg_rs::{Monitor, commands::signage};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::Duration;

#[test]
fn power_over_tcp() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut req = [0; 9];
        s.read_exact(&mut req).unwrap();
        assert_eq!(&req, b"ka 01 02\r");
        s.write_all(b"a 01 OK02x").unwrap();
        let mut req = [0; 9];
        s.read_exact(&mut req).unwrap();
        assert_eq!(&req, b"ka 01 FF\r");
        s.write_all(b"a 01 OK01x").unwrap();
    });
    let mut m = Monitor::connect(addr, Duration::from_secs(5), 1).unwrap();
    m.execute(signage::Power { state: 2 }.write().unwrap())
        .unwrap();
    assert_eq!(m.execute(signage::Power::read()).unwrap().state, 1);
    server.join().unwrap();
}

#[test]
fn connect_errors() {
    let t = Duration::from_millis(200);
    assert!(matches!(
        Monitor::connect("127.0.0.1:1", t, 0),
        Err(lg_rs::Error::InvalidId)
    ));
    assert!(matches!(
        Monitor::connect("127.0.0.1:1", t, 1001),
        Err(lg_rs::Error::InvalidId)
    ));
    // Bind then drop to obtain a closed local port.
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    assert!(matches!(
        Monitor::connect(("127.0.0.1", port), t, 1),
        Err(lg_rs::Error::Io(_))
    ));
}
