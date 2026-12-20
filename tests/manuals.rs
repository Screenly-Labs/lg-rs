//! Fixed examples and table-derived vectors independent of the record macros.
use lg_rs::{Error, Monitor, commands::*, protocol::Request};
use std::fmt::Debug;
use std::io::{self, Read, Write};

#[derive(Default)]
struct Stream {
    rx: &'static [u8],
    tx: Vec<u8>,
}
impl Read for Stream {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        self.rx.read(b)
    }
}
impl Write for Stream {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.tx.write(b)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
fn vector<R: Debug>(req: Request<R>, sent: &str, reply: &'static str) -> R {
    let mut display = Monitor::new(
        Stream {
            rx: reply.as_bytes(),
            ..Default::default()
        },
        1,
    )
    .unwrap();
    let value = display.execute(req).unwrap();
    let stream = display.into_inner();
    assert_eq!(stream.tx, format!("{sent}\r").as_bytes());
    assert!(stream.rx.is_empty());
    value
}

#[test]
fn generations() {
    // 3828VA0305D p.46, power example for Set ID 3.
    let power = plasma::Power { value: 1 }.write().unwrap();
    assert_eq!(power.baud(), 2400);
    assert_eq!(power.encode(3).unwrap(), b"p 3 1\r");
    assert_eq!(power.decode(3, b"3:OKx1x").unwrap().value, 1);
    assert_eq!(
        vector(plasma::PowerSource::read(), "p 1 FF", "1:OKx4x").source,
        4
    );
    assert!(matches!(power.decode(3, b"3:NGx"), Err(Error::NegativeAck)));
    // MT-42PZ40/41 pp.23–24, 42PX3RV p.36 and LK59 section p.8.
    assert_eq!(early_tv::Power::read().baud(), 115200);
    assert!(matches!(
        px::Power::read().decode(1, b"a 01 NG02x"),
        Err(Error::Unsupported)
    ));
    assert!(px::Red { value: 81 }.write().is_err());
    assert!(tv::Sharpness { value: 51 }.write().is_err());
    assert_eq!(tv::Equalizer::new(5, 20).unwrap().value, 0x94);
    assert!(tv::Equalizer::new(6, 20).is_err());
    // LW47 p.154 omits the address. 50PC1DR PDF p.138 returns only five bytes.
    vector(
        lw::ThreeDSize {
            option: 3,
            value: 1,
        }
        .write()
        .unwrap(),
        "xv 01 03 01",
        "v OK0301x",
    );
    assert_eq!(
        vector(
            dvr::tune(20, 20, 3, 0x82).unwrap(),
            "ma 01 14 00 14 00 03 82",
            "a 01 OK1400140003x"
        ),
        (20, 20, 3)
    );
    // 42LB7RF p.101.
    assert_eq!(
        vector(
            lb::programme(199, false, true).unwrap(),
            "ma 01 C7 00 00",
            "a 01 OKC7x"
        ),
        199
    );
    assert!(lb::programme(100, false, false).is_err());
    // MFL72107202 pp.34–36.
    assert_eq!(
        vector(
            oled::priorities(&[0x90, 0x20]).unwrap(),
            "mj 01 90 20",
            "j 01 OK9020x"
        ),
        [0x90, 0x20]
    );
    assert!(
        oled::Tune {
            high: 0x27,
            low: 0x10,
            source: 0x10
        }
        .write()
        .is_err()
    );
    vector(
        oled::BlockDvb {
            physical: 30,
            high: 3,
            low: 32,
            source: 16,
            block: 1,
        }
        .write()
        .unwrap(),
        "md 01 1E 03 20 10 01",
        "d 01 OK1E03201001x",
    );
    // LED TV MFL71697902 p.33.
    vector(
        commercial_tv::Play { value: 1 }.write().unwrap(),
        "sn 01 A8 01",
        "n 01 OKa8 01x",
    );
}

macro_rules! diagnostics {
    ($profile:ident) => {
        assert_eq!(
            vector(
                $profile::serial_number(),
                "fy 01 FF",
                "y 01 OKLG01234567890x"
            ),
            "LG01234567890"
        );
        assert_eq!(
            vector($profile::software_version(), "fz 01 FF", "z 01 OK010203x"),
            "010203"
        );
        assert_eq!(vector($profile::elapsed(), "dl 01 FF", "l 01 OK0100x"), 256);
    };
}
#[test]
fn identity() {
    // Serial number, S/W version and elapsed time sections of each LG manual.
    diagnostics!(m4224); // PDF pp.60,72–73
    diagnostics!(m3204); // PDF pp.76,86–87
    diagnostics!(m4214); // PDF pp.73,83–84
    diagnostics!(wv); // pp.76–77
    diagnostics!(ws); // pp.63,65
    diagnostics!(wv50); // pp.79–80
    diagnostics!(wv30); // p.77
    diagnostics!(ws10); // pp.78,80–81
    diagnostics!(vl10); // pp.43,46
    diagnostics!(signage); // webOS 3.2 p.63
    diagnostics!(six); // 110UM5K-B p.101
    diagnostics!(led); // webOS 4.0 LED p.70
    diagnostics!(webos2); // webOS 2.0 p.43
    diagnostics!(webos3); // webOS 3.0 p.48
    diagnostics!(sm5); // SM5B/SM5KB PDF p.67
}

// LG Digital Signage webOS 3.2 pp.66,69,72–75 and 4.0 LED pp.73,76,78–81.
macro_rules! shared {
    ($profile:ident) => {
        let mode = IpMode::Manual {
            address: [10, 177, 223, 241].into(),
            mask: [255, 255, 254, 0].into(),
            gateway: [10, 177, 222, 1].into(),
        };
        assert_eq!(
            vector(
                $profile::stage_ip(mode),
                "sn 01 80 01 010177223241 255255254000 010177222001",
                "n 01 OK8001010177223241255255254000010177222001x"
            ),
            mode
        );
        assert_eq!(
            vector($profile::staged_ip(), "sn 01 80 FF", "n 01 OK8000x"),
            IpMode::Auto
        );
        let dns = std::net::Ipv4Addr::new(156, 147, 35, 18);
        assert_eq!(
            vector(
                $profile::stage_dns(dns),
                "sn 01 81 156147035018",
                "n 01 OK81156147035018x"
            ),
            dns
        );
        assert_eq!(
            vector(
                $profile::staged_dns(),
                "sn 01 81 FF",
                "n 01 OK81156147035018x"
            ),
            dns
        );
        // LG Digital Signage 3.2 p.69 and 4.0 LED p.76, Network Settings
        // examples 2 and 4 combined in sn 82 FF field order. Separators unspecified.
        for reply in [
            "n 01 OK82010177223241255255254000010177222001156147035018x",
            "n 01 OK82010177223241 255255254000 010177222001 156147035018x",
        ] {
            let settings = vector($profile::wired_network(), "sn 01 82 FF", reply);
            assert_eq!(settings.dns, dns);
            assert_eq!(
                IpMode::Manual {
                    address: settings.address,
                    mask: settings.mask,
                    gateway: settings.gateway
                },
                mode
            );
        }
        assert_eq!(
            vector(
                $profile::current_network(),
                "sn 01 82 FF",
                "n 01 OK82010177223241255255254000010177222001156147035018x"
            )
            .len(),
            48
        );
        assert_eq!(
            vector(
                $profile::priorities(&[0x90, 0xc0]).unwrap(),
                "mj 01 90 C0",
                "j 01 OK90C0x"
            ),
            [0x90, 0xc0]
        );
        assert_eq!(
            vector(
                $profile::brightness_at(Slot(1)).unwrap(),
                "ss 01 F1 FF FF",
                "s 01 OK071E46x"
            )
            .backlight,
            70
        );
        assert_eq!(
            vector($profile::brightness_list(), "ss 01 FF", "s 01 OK071E46x").len(),
            1
        );
        vector(
            $profile::delete_brightness(Delete::One(Slot(1))).unwrap(),
            "ss 01 E1 FF FF",
            "s 01 OKE1FFFFx",
        );
        vector(
            $profile::delete_holiday(Delete::All).unwrap(),
            "sn 01 9B E0",
            "n 01 OK9BE0x",
        );
        vector(
            $profile::holiday_at(Slot(2)).unwrap(),
            "sn 01 9B F2 FF",
            "n 01 OK9BF20F0101010201x",
        );
        assert!(
            $profile::holiday_at(Slot(2))
                .unwrap()
                .decode(1, b"n 01 OK9BF10F0101010201x")
                .is_err()
        );
        vector(
            $profile::TileMode::grid(3, 2).unwrap().write().unwrap(),
            "dd 01 32",
            "d 01 OK32x",
        );
        vector(
            $profile::MultiScreen::pip(0x90, 0x91, 0x92, 0xc0)
                .write()
                .unwrap(),
            "xc 01 10 90 91 92 C0",
            "c 01 OK 10909192C0x",
        );
    };
}
#[test]
fn signage_frames() {
    // webOS 3.0 p.56 prints the Time Sync ACK as `n 01 OK 16 01x`.
    let sync = webos3::TimeSync { value: 1 }.write().unwrap();
    assert_eq!(sync.decode(1, b"n 01 OK 16 01x").unwrap().value, 1);
    assert_eq!(sync.decode(1, b"n 01 OK1601x").unwrap().value, 1);
    assert!(sync.decode(1, b"n 01 OK 17 01x").is_err());
    shared!(signage);
    shared!(led);
    // LG 110UM5K-B pp.101–112, serial, fail-over, network, tile, multi-screen and schedules.
    shared!(six);
    // LG webOS 3.2 pp.74,77 and 4.0 LED p.89.
    vector(
        signage::weekly_at(Slot(1)).unwrap(),
        "sn 01 9A F1 FF",
        "n 01 OK9AF10108001000x",
    );
    vector(
        signage::delete_weekly(Delete::All).unwrap(),
        "sn 01 9A E0",
        "n 01 OK9AE0x",
    );
    vector(
        signage::change_pin([0; 4], [1; 4]).unwrap(),
        "sn 01 A7 00001111",
        "n 01 OKa7 00001111x",
    );
    // LG webOS 4.0 LED pp.74,85–86,89 and 110UM5K-B pp.105,116–117,120.
    macro_rules! peripherals {
        ($model:ident) => {{
            vector(
                $model::change_password([0; 6], [1; 6]).unwrap(),
                "sn 01 A7 000000 111111",
                "n 01 OKa7 000000 111111x",
            );
            assert!($model::change_password([10; 6], [1; 6]).is_err());
            assert_eq!(
                vector($model::fan_speeds(), "sv 01 09 FF", "v 01 OK0901002008x"),
                [256, 8200]
            );
            assert_eq!(
                vector($model::illumination(), "sv 01 17 FF", "v 01 OK1703E8x"),
                1000
            );
            assert_eq!(vector($model::set_id(), "jx 01 FF", "x 01 OK31x"), 1);
            assert_eq!(
                $model::set_id().decode(1000, b"x 3e8 OK31303030x").unwrap(),
                1000
            );
            assert_eq!(
                vector(
                    $model::change_id(1000).unwrap(),
                    "jx 01 03 E8",
                    "x 01 OK03E8x"
                ),
                1000
            );
            assert!(vector(
                $model::lcin_power(true),
                "sn 01 B8 0001",
                "n 01 OKB80001x"
            ));
            assert_eq!(
                vector(
                    $model::lcin_brightness(None).unwrap(),
                    "sn 01 B8 01FF",
                    "n 01 OKB80164x"
                ),
                100
            );
            assert_eq!(
                vector(
                    $model::transfer("01").unwrap(),
                    "sn 01 CB 01",
                    "n 01 OKCB02x"
                ),
                "02"
            );
            assert!($model::transfer("01\r").is_err());
        }};
    }
    peripherals!(led);
    peripherals!(six);
    assert!(
        led::BrightnessRange {
            maximum: 0,
            level: 6
        }
        .write()
        .is_err()
    );
}
#[test]
fn timers() {
    macro_rules! slots {
        ($m:ident,$on:literal,$off:literal) => {
            vector($m::timer_on_at(Slot(1)).unwrap(), "fd 01 F1 FF FF", $on);
            vector($m::timer_off_at(Slot(1)).unwrap(), "fe 01 F1 FF FF", $off);
            vector(
                $m::delete_timer_on(Delete::All).unwrap(),
                "fd 01 E0 FF FF",
                "d 01 OKE0FFFFx",
            );
            vector(
                $m::delete_timer_off(Delete::One(Slot(1))).unwrap(),
                "fe 01 E1 FF FF",
                "e 01 OKE1FFFFx",
            );
        };
    }
    // M3204C pp.79–81, M4214C pp.76–78, 84WS70MS pp.66–68, LED pp.84–85.
    slots!(m3204, "d 01 OK3F0203x", "e 01 OK3F0203x");
    slots!(m4214, "d 01 OK3F0203x", "e 01 OK3F0203x");
    slots!(ws, "d 01 OKF1040203x", "e 01 OKF1040203x");
    // 47WV50 p.74 examples 1 and 2 (the manual prints lowercase hex).
    slots!(wv50, "d 01 OKF1040203x", "e 01 OKF1040203x");
    slots!(led, "d 01 OK040203x", "e 01 OK040203x");
    // LG 110UM5K-B pp.115–116.
    slots!(six, "d 01 OK040203x", "e 01 OK040203x");
    vector(
        m3204::timer_input_at(Slot(1)).unwrap(),
        "fu 01 F1 FF",
        "u 01 OKF102x",
    );
    vector(
        m4214::timer_input_at(Slot(1)).unwrap(),
        "fu 01 F1 FF",
        "u 01 OKF102x",
    );
    vector(
        ws::timer_input_at(Slot(1)).unwrap(),
        "fu 01 F1 FF",
        "u 01 OKF190x",
    );
    // M4224C/F pp.64–65.
    vector(
        m4224::TimerOn::at(2).unwrap(),
        "fd 01 02 FF FF",
        "d 01 OK020203x",
    );
    vector(
        m4224::TimerOff::at(2).unwrap(),
        "fe 01 02 FF FF",
        "e 01 OK020203x",
    );
    // 65UH5J-H pp.110–111.
    use uh::Capacity::*;
    vector(
        uh::timer_on_at(Sixteen, Slot(16)).unwrap(),
        "fd 01 A1 FF FF",
        "d 01 OK040203x",
    );
    vector(
        uh::timer_off_at(TwentyOne, Slot(21)).unwrap(),
        "fe 01 A6 FF FF",
        "e 01 OK040203x",
    );
    vector(
        uh::delete_timer_on(Sixteen, Delete::One(Slot(16))).unwrap(),
        "fd 01 B1 FF FF",
        "d 01 OKB1FFFFx",
    );
    vector(
        uh::delete_timer_off(TwentyOne, Delete::One(Slot(21))).unwrap(),
        "fe 01 B6 FF FF",
        "e 01 OKB6FFFFx",
    );
    assert!(uh::timer_off_at(Sixteen, Slot(17)).is_err());
}

#[test]
fn invalid_and_cross_profile_frames() {
    // Digital Signage webOS 4.0 LED pp.65,72,74,78,89.
    let req = led::Signal::read();
    for frame in [
        b"v 01 OK0301x",
        b"v 02 OK0201x",
        b"v 01 OK02FFx",
        b"v 01 OK0201!",
    ] {
        assert!(matches!(req.decode(1, frame), Err(Error::InvalidReply)));
    }
    assert!(led::fan_speeds().decode(1, b"v 01 OK0900x").is_err());
    assert!(led::fan_speeds().decode(1, b"v 01 OK092009x").is_err());
    assert!(led::TileMode::grid(16, 1).is_err());
    assert!(led::TileId { value: 226 }.write().is_err());
    assert!(led::MultiScreen::pbp(1, [0x90; 4]).is_err());
    assert!(led::MultiScreen::pbp(2, [0; 4]).is_err());
    vector(
        led::MultiScreen::pbp(2, [0x90, 0x91, 0x92, 0xc0])
            .unwrap()
            .write()
            .unwrap(),
        "xc 01 22 90 91 92 C0",
        "c 01 OK 22909192C0x",
    );
    // LK59 section p.6 and webOS 4.0 LED pp.65–66.
    assert!(tv::Power::read().encode(100).is_err());
    assert_eq!(
        led::Power::REBOOT.write().unwrap().encode(1000).unwrap(),
        b"ka 3E8 02\r"
    );
    assert!(led::Power::read().encode(0).is_err());
    // M3204C p.71 ACK uses ID zero, and LW47 p.154 omits the address.
    vector(
        m3204::TileMode { value: 0x23 }.write().unwrap(),
        "dd 01 23",
        "d 00 OK23x",
    );
    assert!(m3204::TileMode { value: 0x20 }.write().is_err());
    assert!(
        lw::ThreeDSize {
            option: 3,
            value: 1
        }
        .write()
        .unwrap()
        .decode(1, b"v 01 OK0301x")
        .is_err()
    );
}

// Replies after the command echo, from the 2007–2009 US TV manuals.
fn echoed<R: Debug>(req: Request<R>, id: u8, sent: &str, reply: &'static str) -> R {
    let mut display = Monitor::new(
        Stream {
            rx: reply.as_bytes(),
            ..Default::default()
        },
        id,
    )
    .unwrap();
    let value = display.execute(req).unwrap();
    let stream = display.into_inner();
    assert_eq!(stream.tx, format!("{sent}\r").as_bytes());
    // Only the CR LF that follows the ACK may remain.
    assert_eq!(stream.rx, b"\r\n");
    value
}

#[test]
fn command_echo() {
    // 42LC7D printed p.88: "ka 01 01 (CR) (LF) a 01 OK 01 x (CR) (LF)".
    let power = lc7d::Power { value: 1 }.write().unwrap();
    assert!(power.echoes_command());
    assert_eq!(
        echoed(power, 1, "ka 01 01", "ka 01 01\r\na 01 OK 01 x\r\n").value,
        1
    );
    // The NG example on the same page. Data 2 is an unsupported function.
    assert!(matches!(
        lc7d::Power { value: 1 }
            .write()
            .unwrap()
            .decode(1, b"ka 01 01\r\na 01 NG 01 x"),
        Err(Error::Rejected(1))
    ));
    assert!(matches!(
        lc7d::Power::read().decode(1, b"ka 01 FF\r\na 01 NG02x"),
        Err(Error::Unsupported)
    ));
    // SAC30708020 p.131: Set ID 10 is sent as '0','a' and data in lowercase.
    // The echoed xb must not end the frame at its leading x.
    assert_eq!(
        echoed(
            lg60::Input { value: 0x93 }.write().unwrap(),
            10,
            "xb 0A 93",
            "xb 0A 93\r\nb 0a OK93x\r\n"
        )
        .value,
        0x93
    );
    assert_eq!(
        echoed(
            lh20::Key { code: 0xCE }.write().unwrap(),
            10,
            "mc 0A CE",
            "\r\nmc 0A CE\r\nc 0a OKcex\r\n"
        )
        .code,
        0xCE
    );
    // SAC33601901 p.115: the tuning ACK omits the attribute byte.
    assert_eq!(
        echoed(
            lh20::tune(0, 30, 3, 0x22).unwrap(),
            1,
            "ma 01 00 00 1E 00 03 22",
            "ma 01 00 00 1E 00 03 22\r\na 01 OK00001e0003x\r\n"
        ),
        (0, 30, 3)
    );
    // 47LG90 SAC30708020 REV08, PDF p.137, digital channel 30-3.
    assert_eq!(
        echoed(
            lg90::tune(0, 30, 3, 0x22).unwrap(),
            1,
            "ma 01 00 00 1E 00 03 22",
            "ma 01 00 00 1E 00 03 22\r\na 01 OK00001e0003x\r\n"
        ),
        (0, 30, 3)
    );
    // 42/47/55LH90 SAC33601906 REV01, PDF p.119, digital channel 30-3.
    assert_eq!(
        echoed(
            lh90::tune(0, 30, 3, 0x22).unwrap(),
            1,
            "ma 01 00 00 1E 00 03 22",
            "ma 01 00 00 1E 00 03 22\r\na 01 OK00001e0003x\r\n"
        ),
        (0, 30, 3)
    );
    // 47LG90 SAC30708020 REV08, PDF p.137, digital channel 30-3.
    assert_eq!(
        echoed(
            lg90::tune(0, 30, 3, 0x22).unwrap(),
            1,
            "ma 01 00 00 1E 00 03 22",
            "ma 01 00 00 1E 00 03 22\r\na 01 OK00001e0003x\r\n"
        ),
        (0, 30, 3)
    );
    // LD420/450/520 and LE5300/5500/7300 SAC34134204 REV10, PDF p.157, digital channel 30-3.
    assert_eq!(
        echoed(
            ld420::tune(0, 30, 3, 0x22).unwrap(),
            1,
            "ma 01 00 00 1E 00 03 22",
            "ma 01 00 00 1E 00 03 22\r\na 01 OK00001e0003x\r\n"
        ),
        (0, 30, 3)
    );
    // 47LG90 SAC30708020 REV08, PDF p.137, digital channel 30-3.
    assert_eq!(
        echoed(
            lg90::tune(0, 30, 3, 0x22).unwrap(),
            1,
            "ma 01 00 00 1E 00 03 22",
            "ma 01 00 00 1E 00 03 22\r\na 01 OK00001e0003x\r\n"
        ),
        (0, 30, 3)
    );
    // 42/47/55LH90 SAC33601906 REV01, PDF p.119, digital channel 30-3.
    assert_eq!(
        echoed(
            lh90::tune(0, 30, 3, 0x22).unwrap(),
            1,
            "ma 01 00 00 1E 00 03 22",
            "ma 01 00 00 1E 00 03 22\r\na 01 OK00001e0003x\r\n"
        ),
        (0, 30, 3)
    );
    // 47LG90 SAC30708020 REV08, PDF p.137, digital channel 30-3.
    assert_eq!(
        echoed(
            lg90::tune(0, 30, 3, 0x22).unwrap(),
            1,
            "ma 01 00 00 1E 00 03 22",
            "ma 01 00 00 1E 00 03 22\r\na 01 OK00001e0003x\r\n"
        ),
        (0, 30, 3)
    );
    // LX9500 SAC34134205, PDF p.187, digital channel 30-3.
    assert_eq!(
        echoed(
            lx9500::tune(0, 30, 3, 0x22).unwrap(),
            1,
            "ma 01 00 00 1E 00 03 22",
            "ma 01 00 00 1E 00 03 22\r\na 01 OK00001e0003x\r\n"
        ),
        (0, 30, 3)
    );
    // 47LG90 SAC30708020 REV08, PDF p.137, digital channel 30-3.
    assert_eq!(
        echoed(
            lg90::tune(0, 30, 3, 0x22).unwrap(),
            1,
            "ma 01 00 00 1E 00 03 22",
            "ma 01 00 00 1E 00 03 22\r\na 01 OK00001e0003x\r\n"
        ),
        (0, 30, 3)
    );
    // 42/47/55LH90 SAC33601906 REV01, PDF p.119, digital channel 30-3.
    assert_eq!(
        echoed(
            lh90::tune(0, 30, 3, 0x22).unwrap(),
            1,
            "ma 01 00 00 1E 00 03 22",
            "ma 01 00 00 1E 00 03 22\r\na 01 OK00001e0003x\r\n"
        ),
        (0, 30, 3)
    );
    // 47LG90 SAC30708020 REV08, PDF p.137, digital channel 30-3.
    assert_eq!(
        echoed(
            lg90::tune(0, 30, 3, 0x22).unwrap(),
            1,
            "ma 01 00 00 1E 00 03 22",
            "ma 01 00 00 1E 00 03 22\r\na 01 OK00001e0003x\r\n"
        ),
        (0, 30, 3)
    );
    // LD420/450/520 and LE5300/5500/7300 SAC34134204 REV10, PDF p.157, digital channel 30-3.
    assert_eq!(
        echoed(
            ld420::tune(0, 30, 3, 0x22).unwrap(),
            1,
            "ma 01 00 00 1E 00 03 22",
            "ma 01 00 00 1E 00 03 22\r\na 01 OK00001e0003x\r\n"
        ),
        (0, 30, 3)
    );
    // 47LG90 SAC30708020 REV08, PDF p.137, digital channel 30-3.
    assert_eq!(
        echoed(
            lg90::tune(0, 30, 3, 0x22).unwrap(),
            1,
            "ma 01 00 00 1E 00 03 22",
            "ma 01 00 00 1E 00 03 22\r\na 01 OK00001e0003x\r\n"
        ),
        (0, 30, 3)
    );
    // 42/47/55LH90 SAC33601906 REV01, PDF p.119, digital channel 30-3.
    assert_eq!(
        echoed(
            lh90::tune(0, 30, 3, 0x22).unwrap(),
            1,
            "ma 01 00 00 1E 00 03 22",
            "ma 01 00 00 1E 00 03 22\r\na 01 OK00001e0003x\r\n"
        ),
        (0, 30, 3)
    );
    // 47LG90 SAC30708020 REV08, PDF p.137, digital channel 30-3.
    assert_eq!(
        echoed(
            lg90::tune(0, 30, 3, 0x22).unwrap(),
            1,
            "ma 01 00 00 1E 00 03 22",
            "ma 01 00 00 1E 00 03 22\r\na 01 OK00001e0003x\r\n"
        ),
        (0, 30, 3)
    );
    assert!(lh20::tune(0, 30, 3, 0x17).is_err());
    // 38289U0527B p.56 documents no echo, so an echoed frame is rejected.
    let mute = lc2d::AudioMute { value: 1 }.write().unwrap();
    assert!(!mute.echoes_command());
    assert!(mute.decode(1, b"ke 01 01\r\ne 01 OK01x").is_err());
    assert_eq!(mute.decode(1, b"e 01 OK01x").unwrap().value, 1);
}

// webOS 2.0 pp.40–41,46,48,52, webOS 3.0 pp.44–46,51,54,58,60 and
// SM5B/SM5KB PDF pp.64–66,70,72: the printed examples for each command.
macro_rules! owner_signage {
    ($m:ident) => {
        assert_eq!(
            $m::Power::ON.write().unwrap().encode(1000).unwrap(),
            b"ka 3E8 01\r"
        );
        assert!($m::Power::read().encode(1001).is_err());
        vector(
            $m::TimerOff {
                repeat: 4,
                hour: 2,
                minute: 3,
            }
            .write()
            .unwrap(),
            "fe 01 04 02 03",
            "e 01 OK040203x",
        );
        vector(
            $m::timer_on_at(Slot(1)).unwrap(),
            "fd 01 F1 FF FF",
            "d 01 OKF1040203x",
        );
        vector(
            $m::delete_timer_on(Delete::One(Slot(1))).unwrap(),
            "fd 01 E1 FF FF",
            "d 01 OKE1FFFFx",
        );
        vector(
            $m::timer_input_at(Slot(1)).unwrap(),
            "fu 01 F1 FF",
            "u 01 OKF1A0x",
        );
        assert_eq!(
            vector(
                $m::Date {
                    since_2010: 0x1b,
                    month: 12,
                    day: 31
                }
                .write()
                .unwrap(),
                "fa 01 1B 0C 1F",
                "a 01 OK1B0C1Fx"
            )
            .since_2010,
            27
        );
        assert!($m::Date::read().decode(1, b"a 01 OK030101x").is_err());
        let mode = IpMode::Manual {
            address: [10, 177, 223, 241].into(),
            mask: [255, 255, 254, 0].into(),
            gateway: [10, 177, 222, 1].into(),
        };
        vector(
            $m::stage_ip(mode),
            "sn 01 80 01 010177223241 255255254000 010177222001",
            "n 01 OK8001010177223241255255254000010177222001x",
        );
        vector($m::stage_ip(IpMode::Auto), "sn 01 80 00", "n 01 OK8000x");
        vector(
            $m::stage_dns([156, 147, 35, 18].into()),
            "sn 01 81 156147035018",
            "n 01 OK81156147035018x",
        );
        vector(
            $m::ApplyNetwork { target: 0x80 }.write().unwrap(),
            "sn 01 82 80",
            "n 01 OK8280x",
        );
        assert_eq!(
            vector(
                $m::priorities(&[0x90, 0xc0], 0xe1).unwrap(),
                "mj 01 90 C0 E1",
                "j 01 OK90C0E1x"
            ),
            [0x90, 0xc0, 0xe1]
        );
        assert!($m::priorities(&[0xe1], 0xe1).is_err());
        assert!($m::priorities(&[0x90], 0x90).is_err());
        vector(
            $m::TileMode::grid(3, 2).unwrap().write().unwrap(),
            "dd 01 32",
            "d 01 OK32x",
        );
    };
}
macro_rules! brightness {
    ($m:ident) => {
        assert_eq!(
            vector(
                $m::brightness_at(Slot(1)).unwrap(),
                "ss 01 F1 FF FF",
                "s 01 OK071E46x"
            )
            .backlight,
            70
        );
        assert_eq!(
            vector($m::brightness_list(), "ss 01 FF", "s 01 OK071E46x").len(),
            1
        );
        vector(
            $m::delete_brightness(Delete::One(Slot(1))).unwrap(),
            "ss 01 E1 FF FF",
            "s 01 OKE1FFFFx",
        );
        vector(
            $m::BrightnessSchedule {
                hour: 7,
                minute: 30,
                backlight: 70,
            }
            .write()
            .unwrap(),
            "ss 01 07 1E 46",
            "s 01 OK071E46x",
        );
    };
}
#[test]
fn webos_owner_frames() {
    owner_signage!(webos2);
    owner_signage!(webos3);
    owner_signage!(sm5);
    brightness!(webos2);
    brightness!(webos3);
    // webOS 3.0 p.60, Holiday Schedule examples 1–4.
    vector(
        webos3::HolidaySchedule {
            start_month: 1,
            start_day: 7,
            end_month: 12,
            end_day: 24,
        }
        .write()
        .unwrap(),
        "sn 01 1B 01 07 0C 18",
        "n 01 OK1B01070C18x",
    );
    vector(
        webos3::delete_holiday(Delete::One(Slot(1))).unwrap(),
        "sn 01 1B E1 FF FF FF",
        "n 01 OK1BE1FFFFFFx",
    );
    vector(
        webos3::holiday_at(Slot(1)).unwrap(),
        "sn 01 1B F1 FF FF FF",
        "n 01 OK1B01070C18x",
    );
    vector(
        webos3::holiday_list(),
        "sn 01 1B FF FF FF FF",
        "n 01 OK1B01070C18x",
    );
    // webOS 3.0 p.52, fan speed 0 to 2008 hex.
    assert_eq!(
        vector(webos3::FanSpeed::read(), "sv 01 09 FF", "v 01 OK092008x").value(),
        8200
    );
    // Inputs differ per guide: HDMI3/DVI-D 96 in 2.0, OPS 98 in 3.0, neither in SM5.
    assert!(webos2::Input { value: 0x98 }.write().is_err());
    assert!(webos3::Input { value: 0x96 }.write().is_err());
    assert!(sm5::Input { value: 0x92 }.write().is_err());
    assert!(sm5::Reset { value: 1 }.write().is_err());
    vector(
        webos2::Freeze::ON.write().unwrap(),
        "kx 01 00",
        "x 01 OK00x",
    );
    vector(
        webos2::MultiScreen {
            layout: 0x22,
            main: 0x90,
            sub1: 0x96,
            sub2: 0x20,
            sub3: 0x20,
        }
        .write()
        .unwrap(),
        "xc 01 22 90 96 20 20",
        "c 01 OK 2290962020x",
    );
}

#[test]
fn older_monitors_and_plasma() {
    // M4210N-B21 PDF p.51 and M4210C-BA viewer p.53: tile ACK uses ID 00, 11 is not listed.
    vector(
        m4210n::TileMode { value: 0x22 }.write().unwrap(),
        "dd 01 22",
        "d 00 OK22x",
    );
    assert!(m4210c::TileMode { value: 0x11 }.write().is_err());
    assert!(m4210c::TileMode { value: 0x45 }.write().is_err());
    assert!(m4210n::Input { value: 2 }.write().is_err());
    // M4210N-B21 PDF p.43 lists NG data 2 as not supported.
    assert!(matches!(
        m4210n::Power::read().decode(1, b"a 01 NG02x"),
        Err(Error::Unsupported)
    ));
    assert_eq!(vector(m4210c::elapsed(), "dl 01 FF", "l 01 OK1F4x"), 0x1F4);
    // M3202C viewer pp.58 and 60: three-field time and per-day timer reads.
    vector(
        m4212c::Clock {
            weekday: 6,
            hour: 0x17,
            minute: 0x3B,
        }
        .write()
        .unwrap(),
        "fa 01 06 17 3B",
        "a 01 OK06173Bx",
    );
    let on = vector(
        m4212c::TimerOn::at(7).unwrap(),
        "fd 01 07 FF FF",
        "d 01 OK07083Bx",
    );
    assert_eq!((on.weekday, on.hour, on.minute), (7, 8, 0x3B));
    assert!(m4212c::TimerOff::at(8).is_err());
    assert!(m4212c::ExternalInput { value: 0x41 }.write().is_ok());
    // RU-42PZ61 p.41: tune channel 0E on cable, sub picture; air starts at 02.
    vector(
        pz61::Channel {
            physical: 0x0E,
            reserved1: 0,
            reserved2: 0,
            attribute: 0x11,
        }
        .write()
        .unwrap(),
        "ma 01 0E 00 00 11",
        "a 01 OK0E 00 00 11x",
    );
    for (physical, attribute) in [(0x01, 0x00), (0x46, 0x00), (0x0D, 0x01)] {
        assert!(
            pz61::Channel {
                physical,
                reserved1: 0,
                reserved2: 0,
                attribute,
            }
            .write()
            .is_err()
        );
    }
    // RU-42PZ61 p.41 accepts picture size 20; RU-42PX10 p.38 stops at 14.
    assert!(pz61::PictureSize { value: 0x20 }.write().is_ok());
    assert!(px10::PictureSize { value: 0x15 }.write().is_err());
    // U514A p.36 and MW-71PY10 p.35: split zoom 2, 4 and 9 way selections.
    assert!(pm1m::SplitZoom { value: 0x45 }.write().is_ok());
    assert!(mw71::SplitZoom { value: 0x25 }.write().is_err());
    assert!(pm1m::AudioMute { value: 2 }.write().is_err());
}

#[test]
fn pre_webos_signage() {
    macro_rules! seven {
        ($m:ident) => {
            // Off/On Timer examples 1–3 and On Timer Input example 2.
            let off = $m::TimerOff {
                repeat: 0x04,
                hour: 0x02,
                minute: 0x03,
            };
            assert_eq!(
                vector(off.write().unwrap(), "fe 01 04 02 03", "e 01 OK040203x"),
                off
            );
            vector(
                $m::timer_on_at(Slot(1)).unwrap(),
                "fd 01 F1 FF FF",
                "d 01 OK040203x",
            );
            vector(
                $m::delete_timer_off(Delete::One(Slot(1))).unwrap(),
                "fe 01 E1 FF FF",
                "e 01 OKE1FFFFx",
            );
            assert!($m::timer_on_at(Slot(8)).is_err());
            assert_eq!(
                vector(
                    $m::timer_input_at(Slot(1)).unwrap(),
                    "fu 01 F1 FF",
                    "u 01 OKF190x"
                ),
                [0xF1, 0x90]
            );
        };
    }
    seven!(ls75);
    seven!(se3);
    seven!(lv35);
    // LS75A PDF pp.60–70: Set ID up to 3E8, year 04 = 2014, fu 01 90,
    // sd 01 01 ff ff ff ff, columns before rows.
    assert_eq!(ls75::Power::read().encode(1000).unwrap(), b"ka 3E8 FF\r");
    assert!(ls75::Power::read().encode(1001).is_err());
    vector(
        ls75::Date {
            since_2010: 0x04,
            month: 1,
            day: 1,
        }
        .write()
        .unwrap(),
        "fa 01 04 01 01",
        "a 01 OK040101x",
    );
    assert!(
        ls75::Date {
            since_2010: 0x03,
            month: 1,
            day: 1
        }
        .write()
        .is_err()
    );
    vector(
        ls75::TimerInput { value: 0x90 }.write().unwrap(),
        "fu 01 90",
        "u 01 OK90x",
    );
    vector(
        ls75::DaylightStart::read(),
        "sd 01 01 FF FF FF FF",
        "d 01 OK0103020002x",
    );
    assert_eq!(ls75::TileMode::grid(3, 2).unwrap().columns_rows, 0x32);
    // SE3KB PDF pp.80–82 and LV35A p.62: fu 01 60, rows before columns.
    vector(
        se3::TimerInput { value: 0x60 }.write().unwrap(),
        "fu 01 60",
        "u 01 OK60x",
    );
    vector(
        lv35::TimerInput { value: 0x60 }.write().unwrap(),
        "fu 01 60",
        "u 01 OK60x",
    );
    assert_eq!(se3::TileMode::grid(3, 2).unwrap().rows_columns, 0x23);
    assert_eq!(lv35::TileMode::grid(3, 2).unwrap().rows_columns, 0x23);
    assert!(
        se3::Date {
            since_2010: 0x15,
            month: 1,
            day: 1
        }
        .write()
        .is_err()
    );
    assert!(
        lv35::Date {
            since_2010: 0x1E,
            month: 1,
            day: 1
        }
        .write()
        .is_ok()
    );
}

#[test]
fn coverage_includes_every_record() {
    let readme = include_str!("../README.md");
    macro_rules! check {
        ($($profile:ident),+)=>{$(
            for &(name,op,page) in $profile::RECORDS{
                let row=format!("`{op}` | {name} | ");
                let source=format!("{} {page}",stringify!($profile));
                assert!(readme.lines().any(|line|line.starts_with(&row)&&line.contains(&source)),"{row}{source}");
            }
        )+}
    }
    check!(
        plasma,
        early_tv,
        px,
        dvr,
        lb,
        lk,
        lw,
        ln,
        tv,
        commercial_tv,
        oled,
        m4224,
        m3204,
        m4214,
        wv,
        ws,
        wv50,
        wv30,
        ws10,
        vl10,
        signage,
        signage_update,
        led,
        uh,
        lc2d,
        lc7d,
        lg60,
        lg90,
        lh90,
        ld420,
        lx9500,
        lh20,
        webos2,
        webos3,
        sm5,
        m4210n,
        m4210c,
        m4212c,
        mw71,
        pm1m,
        pz61,
        px10,
        ls75,
        se3,
        lv35,
        bu50rg,
        bx220,
        bg630,
        an110,
        dx630,
        bf60
    );
}

#[test]
fn older_monitor_signage() {
    // 47WV50 p.74 example 3: Monday to Saturday, 02:03.
    let entry = wv50::TimerOff {
        repeat: 4,
        hour: 2,
        minute: 3,
    };
    vector(entry.write().unwrap(), "fe 01 04 02 03", "e 01 OK040203x");
    // 47WV50 p.75 examples 1–3.
    vector(
        wv50::TimerInput { value: 0x60 }.write().unwrap(),
        "fu 01 60",
        "u 01 OK60x",
    );
    vector(
        wv50::timer_input_at(Slot(1)).unwrap(),
        "fu 01 F1 FF",
        "u 01 OKF160x",
    );
    vector(
        wv50::ChangeTimerInput {
            slot: 0xF3,
            port: 0x20,
        }
        .write()
        .unwrap(),
        "fu 01 F3 20",
        "u 01 OKF320x",
    );
    // 47WV50 p.81 examples 1 and 2. Example 3 sends 70 for backlight 70,
    // which exceeds the documented 00–64 hex range and is rejected.
    assert_eq!(
        vector(
            wv50::brightness_at(Slot(1)).unwrap(),
            "ss 01 F1 FF FF",
            "s 01 OKF1071E46x"
        )
        .backlight,
        70
    );
    vector(
        wv50::delete_brightness(Delete::One(Slot(1))).unwrap(),
        "ss 01 E1 FF FF",
        "s 01 OKE1FFFFx",
    );
    assert!(
        wv50::BrightnessSchedule {
            hour: 7,
            minute: 0x1e,
            backlight: 0x70
        }
        .write()
        .is_err()
    );
    // 47WV50 p.77, up to five priorities.
    assert_eq!(
        vector(
            wv50::priorities(&[0x60, 0x70, 0x90, 0xc0, 0x91]).unwrap(),
            "mj 01 60 70 90 C0 91",
            "j 01 OK607090C091x"
        ),
        [0x60, 0x70, 0x90, 0xc0, 0x91]
    );
    assert!(wv50::priorities(&[0x60; 6]).is_err());
    // 47WV50 p.82, fan speed limit 20D0 (8400).
    let fan = vector(wv50::FanSpeed::read(), "sv 01 09 FF", "v 01 OK0920D0x");
    assert_eq!(u16::from_be_bytes([fan.high, fan.low]), 8400);
    assert!(wv50::FanSpeed::read().decode(1, b"v 01 OK0920D1x").is_err());
    // 47WV50 p.73 and 47WV30 p.71: 00–14 is 2010–2030.
    vector(
        wv30::Date {
            since_2010: 0x14,
            month: 12,
            day: 31,
        }
        .write()
        .unwrap(),
        "fa 01 14 0C 1F",
        "a 01 OK140C1Fx",
    );
    assert!(
        ws10::Date {
            since_2010: 0x15,
            month: 1,
            day: 1
        }
        .write()
        .is_err()
    );
    // 47WV30 p.72: fd is the on timer, fe the off timer, both read with FF.
    assert_eq!(
        vector(wv30::TimerOn::read(), "fd 01 FF", "d 01 OK061700x").repeat,
        6
    );
    // 42/47/55WS10 p.76: four priorities.
    assert_eq!(
        vector(
            ws10::priorities([0x60, 0x70, 0x90, 0xc0]).unwrap(),
            "mj 01 60 70 90 C0",
            "j 01 OK607090C0x"
        ),
        [0x60, 0x70, 0x90, 0xc0]
    );
    assert!(ws10::TileMode { value: 0x10 }.write().is_err());
    // 47VL10 p.39: status may report 9 (DPM), which cannot be written.
    assert_eq!(
        vector(vl10::PowerStatus::read(), "ka 01 FF", "a 01 OK09x").value,
        9
    );
    assert!(vl10::Power { value: 9 }.write().is_err());
}

#[test]
fn probeam_projector() {
    // BU50RG PDF p.134 example 3: Monday to Saturday, 02:03.
    let entry = bu50rg::TimerOn {
        repeat: 4,
        hour: 2,
        minute: 3,
    };
    vector(entry.write().unwrap(), "fd 01 04 02 03", "d 01 OK040203x");
    // BU50RG PDF p.127 examples 1 and 2: read the DST start and end.
    assert_eq!(
        vector(
            bu50rg::DaylightStart::read(),
            "sd 01 01 FF FF FF FF",
            "d 01 OK0103020017x"
        )
        .month,
        3
    );
    vector(
        bu50rg::DaylightEnd::read(),
        "sd 01 02 FF FF FF FF",
        "d 01 OK020B010002x",
    );
    // BU50RG PDF p.128 examples 1, 3 and 5.
    vector(
        bu50rg::stage_ip(IpMode::Auto),
        "sn 01 80 00",
        "n 01 OK8000x",
    );
    vector(bu50rg::staged_ip(), "sn 01 80 FF", "n 01 OK8000x");
    vector(
        bu50rg::ApplyNetwork { target: 0x80 }.write().unwrap(),
        "sn 01 82 80",
        "n 01 OK8280x",
    );
    // BU50RG PDF p.129: the xc ACK places a space after OK.
    vector(
        bu50rg::MultiScreen {
            layout: 0x22,
            main: 0x90,
            sub1: 0xC0,
            sub2: 0x91,
            sub3: 0x92,
        }
        .write()
        .unwrap(),
        "xc 01 22 90 C0 91 92",
        "c 01 OK 2290C09192x",
    );
    // BU50RG PDF p.120: Set IDs reach 3E8.
    let mut display = Monitor::addressed(
        Stream {
            rx: b"a 3E8 OK01x",
            ..Default::default()
        },
        1000,
    )
    .unwrap();
    assert_eq!(
        display.execute(bu50rg::Power::ON.write().unwrap()).unwrap(),
        bu50rg::Power::ON
    );
    assert_eq!(display.into_inner().tx, b"ka 3E8 01\r");
}

#[test]
fn projectors() {
    // BX220-JD p.26 baud, p.28 and p.30 DTV inputs acknowledged in PC format.
    assert_eq!(bx220::Power::read().baud(), 115200);
    assert_eq!(
        vector(bx220::input_rgb_dtv(), "kb 01 06", "b 01 OK07x").value,
        7
    );
    assert_eq!(
        vector(bx220::input_dvi_dtv(), "kb 01 08", "b 01 OK09x").value,
        9
    );
    assert_eq!(
        vector(bx220::external_input_rgb_dtv(), "xb 01 50", "b 01 OK60x").value,
        0x60
    );
    let dvi = bx220::external_input_dvi_dtv();
    assert_eq!(dvi.baud(), 115200);
    assert!(dvi.decode(1, b"b 01 OK70x").is_err());
    assert_eq!(dvi.decode(1, b"b 01 OK80x").unwrap().value, 0x80);
    assert!(bx220::Input { value: 6 }.write().is_err());
    assert!(matches!(
        bx220::Power::read().decode(1, b"a 01 NG02x"),
        Err(Error::Unsupported)
    ));
    // BG630 p.58: 9600 baud, NG data 00 (illegal code); p.62 ku omits 03.
    assert_eq!(bg630::Power::read().baud(), 9600);
    assert!(matches!(
        bg630::Power::read().decode(1, b"a 01 NG00x"),
        Err(Error::Rejected(0))
    ));
    assert!(bg630::ColorTemperature { value: 3 }.write().is_err());
    assert_eq!(
        vector(
            bg630::MonitorOut { value: 2 }.write().unwrap(),
            "nr 01 02",
            "r 01 OK02x"
        )
        .value,
        2
    );
    // AN110B-JD p.36 baud; p.38 acknowledges DTV inputs unchanged.
    assert_eq!(an110::Input::read().baud(), 115200);
    assert!(an110::Input { value: 6 }.write().is_ok());
    // DX630-JD p.32 baud and p.35 Natural colour temperature.
    assert_eq!(
        dx630::ColorTemperature { value: 4 }.write().unwrap().baud(),
        9600
    );
    // BF50NST/BF60PST section p.17: band 5, step 20 packs to 94.
    assert_eq!(bf60::Equalizer::new(5, 20).unwrap().value, 0x94);
    assert!(bf60::Equalizer::new(1, 21).is_err());
    assert!(bf60::ScreenMute { value: 0x10 }.write().is_ok());
}
