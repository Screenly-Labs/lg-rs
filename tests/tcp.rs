// Set-ID frames over the network control service, against local listeners:
// a normal exchange, a fragmented reply, a stalled partial frame and early EOF.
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

/// Serve one connection: read one request of `len` bytes, then run `reply`.
fn serve(
    len: usize,
    reply: impl FnOnce(&mut std::net::TcpStream) + Send + 'static,
) -> (std::net::SocketAddr, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut req = vec![0; len];
        s.read_exact(&mut req).unwrap();
        reply(&mut s);
    });
    (addr, handle)
}

#[test]
fn fragmented_reply() {
    let (addr, server) = serve(9, |s| {
        for part in [&b"a 0"[..], b"1 O", b"K0", b"1x"] {
            s.write_all(part).unwrap();
            s.flush().unwrap();
            std::thread::sleep(Duration::from_millis(20));
        }
    });
    let mut m = Monitor::connect(addr, Duration::from_secs(5), 1).unwrap();
    assert_eq!(m.execute(signage::Power::read()).unwrap().state, 1);
    server.join().unwrap();
}

#[test]
fn stalled_partial_frame_times_out() {
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let (addr, server) = serve(9, move |s| {
        s.write_all(b"a 01 OK").unwrap();
        // Hold the connection open until the client gives up.
        let _ = rx.recv();
    });
    let mut m = Monitor::connect(addr, Duration::from_millis(200), 1).unwrap();
    let err = m.execute(signage::Power::read()).unwrap_err();
    drop(tx);
    // Unix reports WouldBlock and Windows TimedOut for a read timeout.
    assert!(
        matches!(&err, lg_rs::Error::Io(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut)),
        "{err:?}"
    );
    server.join().unwrap();
}

#[test]
fn eof_before_terminator() {
    let (addr, server) = serve(9, |s| {
        s.write_all(b"a 01 OK0").unwrap();
    });
    let mut m = Monitor::connect(addr, Duration::from_secs(5), 1).unwrap();
    // The server closes after the partial frame, before any terminator.
    let err = m.execute(signage::Power::read()).unwrap_err();
    server.join().unwrap();
    assert!(
        matches!(&err, lg_rs::Error::Io(e) if e.kind() == std::io::ErrorKind::UnexpectedEof),
        "{err:?}"
    );
}
