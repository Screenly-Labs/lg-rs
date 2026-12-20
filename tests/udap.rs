//! LG NetCast UDAP Specifications, Second Screen TV and Companion Apps.
//! Page numbers identify the source for each set of offline vectors.
use lg_rs::udap::*;

#[test]
fn description() {
    // pp.7–11,14. Use a non-example port to detect hard-coded endpoints.
    let (host, s) = Service::Root
        .search(false, "iOS/5.0 UDAP/2.0 iPhone/4")
        .unwrap();
    assert_eq!(host, "239.255.255.250:1900");
    assert!(s.contains("ST: udap:rootservice\r\n"));
    for (service, name) in [
        (Service::Remote, "netrcu"),
        (Service::Text, "smartText"),
        (Service::MobileHome, "mobilehome"),
        (Service::AppToApp, "AppToApp"),
    ] {
        let (host, s) = service.search(true, "UDAP/2.0").unwrap();
        assert_eq!(host, "255.255.255.255:1990");
        assert!(s.contains(&format!("ST: urn:schemas-udap:service:{name}:1\r\n")));
    }
    assert_eq!(location("HTTP/1.1 200 OK\r\nLOCATION: http://192.168.10.51:8080/udap/api/data?target=smartText.xml\r\n\r\n").unwrap(),"http://192.168.10.51:8080/udap/api/data?target=smartText.xml");
    let d=Description::parse(br#"<envelope><device><modelName>TV</modelName></device><port>8123</port><serviceList><service name="netrcu"><apiList><api type="command"><name>HandleTouchClick</name></api></apiList></service></serviceList></envelope>"#).unwrap();
    assert_eq!(d.port, 8123);
    assert_eq!(d.services["netrcu"]["command"], ["HandleTouchClick"]);
}
fn check(r: Request, kind: &str, fields: &str) {
    assert_eq!(r.path, format!("/udap/api/{kind}"));
    assert_eq!(r.method, "POST");
    assert_eq!(
        r.body,
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?><envelope><api type="{kind}">{fields}</api></envelope>"#
        )
    );
    acknowledge(200).unwrap();
    assert!(acknowledge(401).is_err());
}
#[test]
fn pairing() {
    // pp.19–24
    check(
        Pairing::ShowKey.request(),
        "pairing",
        "<name>showKey</name>",
    );
    check(
        Pairing::Hello {
            key: "166350",
            port: 8080,
        }
        .request(),
        "pairing",
        "<name>hello</name><value>166350</value><port>8080</port>",
    );
    let r = Pairing::Bye(8080).request();
    assert_eq!(
        Event::parse(&r.path, r.body.as_bytes()).unwrap(),
        Event::Bye(8080)
    );
    let r = Pairing::Update {
        new: [10, 0, 0, 2].into(),
        expired: [10, 0, 0, 1].into(),
    }
    .request();
    assert_eq!(
        Event::parse(&r.path, r.body.as_bytes()).unwrap(),
        Event::Update {
            new: [10, 0, 0, 2].into(),
            expired: [10, 0, 0, 1].into()
        }
    );
}
#[test]
fn commands() {
    // pp.42–45,62–63 and decimal Annex A pp.74–76
    for n in (1..=15).chain(20..=52).chain(400..=417) {
        check(
            Command::Key(Key::try_from(n).unwrap()).request(),
            "command",
            &format!("<name>HandleKeyInput</name><value>{n}</value>"),
        );
    }
    assert!(Key::try_from(16).is_err());
    let id = AppId::try_from("12345").unwrap();
    for (cmd, data) in [
        (
            Command::Move(-1, 2),
            "<name>HandleTouchMove</name><x>-1</x><y>2</y>",
        ),
        (Command::Click, "<name>HandleTouchClick</name>"),
        (
            Command::WheelUp,
            "<name>HandleTouchWheel</name><value>up</value>",
        ),
        (
            Command::WheelDown,
            "<name>HandleTouchWheel</name><value>down</value>",
        ),
        (
            Command::Channel {
                major: 2,
                minor: 1,
                source_index: 0,
                physical: 3,
            },
            "<name>HandleChannelChange</name><major>2</major><minor>1</minor><sourceIndex>0</sourceIndex><physicalNum>3</physicalNum>",
        ),
        (
            Command::Execute(id, "A&B", "x"),
            "<name>AppExecute</name><auid>12345</auid><appname>A&amp;B</appname><contentId>x</contentId>",
        ),
        (
            Command::Terminate(id, "A"),
            "<name>AppTerminate</name><auid>12345</auid><appname>A</appname>",
        ),
    ] {
        check(cmd.request(), "command", data)
    }
    // pp.69–71
    for (op, verb) in [
        (Action::Run, "run"),
        (Action::Terminate, "term"),
        (Action::Send("msg"), "send"),
    ] {
        let r = op.request(id);
        assert_eq!(r.path, format!("/udap/api/apptoapp/command/12345/{verb}"));
        assert_eq!(r.body, if verb == "send" { "msg" } else { "" });
    }
}
#[test]
fn queries() {
    // pp.50–54,65–67,72–73
    let id = AppId::try_from("12345").unwrap();
    for (q, target, label, data, out) in [
        (
            Query::Volume,
            "volume_info",
            "Volume Info",
            "<mute>false</mute><minLevel>0</minLevel><maxLevel>100</maxLevel><level>25</level>",
            Data::Volume {
                mute: false,
                min: 0,
                max: 100,
                level: 25,
            },
        ),
        (
            Query::ThreeD,
            "is_3d",
            "is3D",
            "<is3D>true</is3D>",
            Data::ThreeD(true),
        ),
        (
            Query::Ui,
            "context_ui",
            "UI Mode",
            "<mode>TouchPad</mode>",
            Data::TouchPad(true),
        ),
        (
            Query::AppCount(Category::All),
            "appnum_get&type=1",
            "App List",
            "<number>5</number>",
            Data::AppCount(5),
        ),
        (
            Query::CurrentChannel,
            "cur_channel",
            "Current Channel",
            "<major>7</major>",
            Data::Rows(vec![Fields::from([("major".into(), "7".into())])]),
        ),
        (
            Query::Channels,
            "channel_list",
            "Channel List",
            "<minor>1</minor>",
            Data::Rows(vec![Fields::from([("minor".into(), "1".into())])]),
        ),
        (
            Query::Apps(Category::Premium, 0, 0),
            "applist_get&type=2&index=0&number=0",
            "App List",
            "<name>A</name>",
            Data::Rows(vec![Fields::from([("name".into(), "A".into())])]),
        ),
    ] {
        assert_eq!(
            q.request().unwrap().path,
            format!("/udap/api/data?target={target}")
        );
        let body = format!(
            r#"<envelope><dataList name="{label}"><data>{data}</data></dataList></envelope>"#
        );
        assert_eq!(q.decode(200, body.as_bytes()).unwrap(), out);
        assert!(q.decode(400, b"").is_err());
    }
    assert!(Query::Apps(Category::MyApps, 2, 1).request().is_err());
    for (q, path, out) in [
        (
            Query::ScreenImage,
            "data?target=screen_image",
            Data::Image(b"12345".to_vec()),
        ),
        (
            Query::Icon(id, "A B"),
            "data?target=appicon_get&auid=12345&appname=A%20B",
            Data::Image(b"12345".to_vec()),
        ),
        (
            Query::AppIdByName("abc"),
            "apptoapp/data/abc",
            Data::Id("12345".into()),
        ),
    ] {
        assert_eq!(q.request().unwrap().path, format!("/udap/api/{path}"));
        assert_eq!(q.decode(200, b"12345").unwrap(), out)
    }
    assert_eq!(
        Query::Status(id).request().unwrap().path,
        "/udap/api/apptoapp/data/12345/status"
    );
    assert_eq!(
        Query::Status(id).decode(200, b"NONE").unwrap(),
        Data::Status(Status::Inactive)
    );
}
#[test]
fn events() {
    // pp.45–50,57–58,64,71
    check(
        Notification::Drag(true).request(),
        "event",
        "<name>DragMode</name><value>true</value>",
    );
    check(
        Notification::Ringing(false).request(),
        "event",
        "<name>CallStateChanged</name><value>ringoff</value>",
    );
    let r = Notification::Cursor(true).request();
    assert_eq!(
        Event::parse(&r.path, r.body.as_bytes()).unwrap(),
        Event::Cursor(true)
    );
    let r = Notification::Text(Edit::Editing, "<NEWS & 24>").request();
    assert_eq!(
        Event::parse(&r.path, r.body.as_bytes()).unwrap(),
        Event::Text {
            state: Edit::Editing,
            text: "<NEWS & 24>".into()
        }
    );
    let parse = |s: &str| {
        Event::parse(
            "/udap/api/event",
            format!(r#"<envelope><api type="event">{s}</api></envelope>"#).as_bytes(),
        )
        .unwrap()
    };
    assert_eq!(
        parse("<name>KeyboardVisible</name><mode>password</mode><value>true</value>"),
        Event::Keyboard {
            visible: true,
            password: true
        }
    );
    assert_eq!(
        parse("<name>3DMode</name><value>false</value>"),
        Event::ThreeD(false)
    );
    assert!(matches!(
        parse("<name>ChannelChanged</name><major>1</major>"),
        Event::Channel(_)
    ));
    assert!(matches!(
        parse("<name>Mobilehome_App_Change</name><action>Delete</action>"),
        Event::AppChange { added: false, .. }
    ));
    assert_eq!(
        parse("<name>Mobilehome_App_Errstate</name><action>Execute</action><detail>BUSY</detail>"),
        Event::AppResult {
            execute: true,
            result: AppResult::Busy
        }
    );
    assert_eq!(
        Event::parse("/udap/api/apptoapp/event/0/send", b"TV App Message!").unwrap(),
        Event::Message("TV App Message!".into())
    );
}

#[test]
fn validated_fields() {
    // Pairing key and XML special characters, pp.19,25–26.
    assert!(Pairing::hello("12 34 56", 8080).is_err());
    assert!(Pairing::hello("01234X", 8080).is_err());
    assert!(
        Pairing::hello("012345", 8080)
            .unwrap()
            .request()
            .body
            .contains("<value>012345</value>")
    );
    let edit = Notification::Text(Edit::Editing, "a\nb").request();
    assert!(edit.body.contains("a&#10;b"));
    // Volume Info, pp.53–54.
    assert!(Query::Volume.decode(200,br#"<envelope><dataList name="Volume Info"><data><mute>true</mute><minLevel>0</minLevel><maxLevel>40</maxLevel><level>41</level></data></dataList></envelope>"#).is_err());
}
#[test]
fn query_rows() {
    // Channel List example 11-1 MBC DTV, pp.51–52. Physical number and index are fixture values.
    let Data::Rows(rows)=Query::Channels.decode(200,br#"<envelope><dataList name="Channel List"><data><chtype>terrestrial</chtype><major>11</major><minor>1</minor><sourceIndex>2</sourceIndex><physicalNum>7</physicalNum><chname>MBC DTV</chname></data></dataList></envelope>"#).unwrap() else{panic!()};
    let ch = Channel::try_from(&rows[0]).unwrap();
    assert_eq!(ch.delivery, Delivery::Terrestrial);
    assert!(ch.tune().request().body.contains(
        "<major>11</major><minor>1</minor><sourceIndex>2</sourceIndex><physicalNum>7</physicalNum>"
    ));
    // Mobile Home App List, pp.62–67.
    let Data::Rows(rows)=Query::Apps(Category::All,0,0).decode(200,br#"<envelope><dataList name="App List"><data><auid>0000000000012345</auid><name>A B</name><type>3</type><cpid>abc</cpid><adult>false</adult><icon_name>img</icon_name></data></dataList></envelope>"#).unwrap() else{panic!()};
    let app = App::try_from(&rows[0]).unwrap();
    assert!(matches!(app.category, Category::MyApps));
    assert!(
        app.icon()
            .request()
            .unwrap()
            .path
            .ends_with("auid=0000000000012345&appname=A%20B")
    );
    assert!(
        app.execute()
            .request()
            .body
            .contains("<contentId>abc</contentId>")
    );
    assert!(
        app.terminate()
            .request()
            .body
            .contains("<name>AppTerminate</name>")
    );
}

#[test]
fn channel_sources() {
    // ChannelChanged, UDAP pp.47–48. TV, numbered external ports and RGB.
    for (kind, name, expected) in [
        ("0", "Antenna", Input::Antenna),
        ("1", "HDMI2", Input::Hdmi(2)),
        ("1", "Component1", Input::Component(1)),
        ("1", "Composite2", Input::Composite(2)),
        ("2", "RGB", Input::Rgb),
    ] {
        let data = Fields::from([
            ("inputSourceType".into(), kind.into()),
            ("inputSourceName".into(), name.into()),
        ]);
        assert_eq!(Input::try_from(&data).unwrap(), expected)
    }
}
