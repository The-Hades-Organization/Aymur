use std::net::UdpSocket;

use aymur_core::{
    Error,
    backup::Store,
    desk::Desk,
    device::with_session,
    link::Simulator,
    memory::check,
    ops::{self, Difference, Light, Mode},
    panel::{self, LightEdit},
    sample::Sample,
    state::{Level, State, place},
};

fn desk() -> (tempfile::TempDir, Sample, Desk) {
    let (dir, mouse) = (tempfile::tempdir().unwrap(), Sample::default());
    let (store, link) = (
        Store {
            dir: dir.path().join("backups"),
            sim: true,
        },
        mouse.clone(),
    );
    (
        dir,
        mouse,
        Desk {
            connect: Box::new(move || Ok(Box::new(link.clone()))),
            store,
        },
    )
}

#[test]
fn the_sample_mouse_is_a_valid_one() {
    assert!(check(&ops::read_state(&mut Sample::default()).unwrap()).is_ok());
}

#[test]
fn state_describes_the_mouse() {
    let state = desk().2.state().unwrap();
    assert_eq!(
        (state.active, &state.problem, state.profiles.len()),
        (Some(0), &None, 5)
    );
    let first = &state.profiles[0];
    assert_eq!(
        first.levels[0],
        Level {
            on: true,
            dpi: 937,
            exact: false
        }
    );
    assert_eq!(
        first.levels[1],
        Level {
            on: false,
            dpi: 1200,
            exact: true
        }
    );
    assert_eq!((first.level, first.speed, first.rate), (Some(0), 8, Some(500)));
    assert_eq!(
        first.light,
        Light {
            color: [0xff, 0x66, 0],
            brightness: Some(3),
            mode: Some(Mode::Wave)
        }
    );
    assert_eq!(
        first.buttons[3..7].iter().map(|name| &*name.pt).collect::<Vec<_>>(),
        ["Avançar", "Clique do meio", "Trocar DPI", "Trocar luz"]
    );
    assert_eq!(state.profiles[3].rate, Some(1000));
}

#[test]
fn unknown_values_are_shown_and_block_writing() {
    let (_dir, mouse, desk) = desk();
    mouse.with(|m| {
        m[0x82..0x86].copy_from_slice(&[0x77, 1, 2, 3]);
        (m[0x44c], m[0x32], m[0x2c]) = (9, 0, 7);
    });
    let state = desk.state().unwrap();
    assert!(state.problem.is_some());
    let first = &state.profiles[0];
    assert_eq!((state.active, first.light.mode, first.rate), (None, None, None));
    assert_eq!(first.buttons[0].pt, "Desconhecido (77010203)");
}

#[test]
fn write_prove_and_restore() {
    let (_dir, mouse, desk) = desk();
    let original = mouse.with(|m| m.clone());
    assert_eq!(desk.backup().unwrap(), None);
    let done = desk.set_dpi(0, 1, 1300).unwrap();
    assert_eq!((done.unchanged, done.state.profiles[0].levels[1].dpi), (false, 1300));
    assert_eq!(desk.compare(&done.after.unwrap()).unwrap(), []);
    assert!(desk.set_dpi(0, 1, 1300).unwrap().unchanged);
    let light = Light {
        color: [0, 0x66, 0xff],
        brightness: Some(2),
        mode: Some(Mode::Fixed),
    };
    assert_eq!(desk.set_light(0, &light).unwrap().state.profiles[0].light, light);
    let first = desk.backups().unwrap().pop().unwrap();
    assert_eq!(first.kind, "completo");
    assert_eq!(
        panel::differences_text(&desk.compare(&first.file).unwrap()).pt,
        "DPI do perfil 1, nível 2; luz do perfil 1"
    );
    let done = desk.restore(&first.file).unwrap();
    assert!(done.warnings.is_empty());
    assert_eq!(mouse.with(|m| m.clone()), original);
    assert!(matches!(desk.set_dpi(1, 0, 800), Err(Error::Stale)));
}

#[test]
fn places_have_names() {
    for (address, name) in [
        (0x2c, "perfil ativo"),
        (0x34, "taxa de envio do perfil 2"),
        (0x449, "luz do perfil 1"),
        (0x457, "luz do perfil 2"),
        (0x42, "nível em uso do perfil 1"),
        (0x4b, "DPI do perfil 1, nível 2"),
        (0x352, "botões do perfil 5"),
        (0x37e, "botões do perfil 5"),
        (0x478, "macros"),
        (0x3000, "0x3000"),
    ] {
        assert_eq!(place(address).pt, name);
    }
    let at = |address| Difference {
        address,
        backup: 0,
        mouse: 1,
    };
    assert_eq!(
        panel::differences_text(&[at(0x4b), at(0x4d), at(0x2c)]).pt,
        "DPI do perfil 1, nível 2; perfil ativo"
    );
}

#[test]
fn dpi_steps_only_through_what_can_be_written() {
    assert_eq!([panel::step(937, true), panel::step(937, false)], [1000, 900]);
    assert_eq!([panel::step(4300, true), panel::step(7200, false)], [7200, 4300]);
    assert_eq!([panel::step(7200, true), panel::step(100, false)], [7200, 100]);
    assert!(panel::dpis().all(|dpi| ops::check_dpi(0, 0, dpi).is_ok()));
}

#[test]
fn the_ruler_goes_both_ways() {
    for dpi in panel::dpis() {
        assert_eq!(panel::from_ruler(panel::to_ruler(dpi.into()), dpi.into()), dpi);
    }
    // One step of the keyboard crosses the gap.
    assert_eq!(
        [panel::from_ruler(44.0, 4300), panel::from_ruler(44.0, 7200)],
        [7200, 4300]
    );
    assert_eq!([panel::from_ruler(0.0, 100), panel::from_ruler(99.0, 100)], [100, 7200]);
    assert_eq!(panel::to_ruler(0), 1.0);
}

#[test]
fn a_color_is_only_chosen_where_it_shows() {
    let stored = Light {
        color: [255, 102, 0],
        brightness: Some(3),
        mode: Some(Mode::Wave),
    };
    let blue = panel::change_light(&stored, None, LightEdit::Color([0, 0, 255])).unwrap();
    assert_eq!(
        blue,
        Light {
            color: [0, 0, 255],
            brightness: Some(3),
            mode: Some(Mode::Fixed)
        }
    );
    let breathing = panel::change_light(&stored, Some(&blue), LightEdit::Mode(Mode::Breathing)).unwrap();
    assert_eq!((breathing.color, breathing.mode), ([0, 0, 255], Some(Mode::Breathing)));
    // A mode without color keeps the stored one, and going back is no change.
    assert_eq!(
        panel::change_light(&stored, Some(&blue), LightEdit::Mode(Mode::Wave)),
        None
    );
    let unknown = Light {
        color: [1, 2, 3],
        brightness: Some(0),
        mode: None,
    };
    let one = panel::change_light(&unknown, None, LightEdit::Brightness(1)).unwrap();
    assert_eq!(
        one,
        Light {
            color: [1, 2, 3],
            brightness: Some(1),
            mode: Some(Mode::Fixed)
        }
    );
    assert_eq!(
        panel::change_light(&unknown, None, LightEdit::Mode(Mode::Fixed))
            .unwrap()
            .brightness,
        Some(3)
    );
}

#[test]
fn words() {
    assert_eq!(panel::parse_color(" #FF6600 "), Some([255, 102, 0]));
    for bad in ["", "ff66", "+f+f+f", "ffção", "ff66000"] {
        assert_eq!(panel::parse_color(bad), None, "{bad}");
    }
    assert_eq!(panel::hex([255, 102, 0]), "ff6600");
    assert_eq!(
        panel::level_text(&Level {
            on: true,
            dpi: 937,
            exact: false
        }),
        "~937"
    );
    let light = |mode| Light {
        color: [255, 102, 0],
        brightness: Some(3),
        mode,
    };
    assert_eq!(panel::light_text(&light(Some(Mode::Fixed))).pt, "ff6600 fixa");
    assert_eq!(panel::light_text(&light(Some(Mode::Breathing))).pt, "ff6600 respirando");
    assert_eq!(panel::light_text(&light(Some(Mode::Off))).pt, "desligada");
    assert_eq!(panel::light_text(&light(None)).pt, "modo desconhecido");
    assert_eq!(panel::when_text("2027-01-01T19:17:41").pt, "01/01/2027, 19:17");
    assert_eq!(panel::when_text("ontem").pt, "ontem");
    assert_eq!(
        [panel::kind_text("antes-set").pt, panel::kind_text("outro").pt],
        ["antes de gravar", "outro"]
    );
}

#[test]
fn simulator_link_carries_one_report_per_datagram() {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let address = socket.local_addr().unwrap();
    let peer = std::thread::spawn(move || {
        let mut sizes = vec![];
        for _ in 0..3 {
            let mut buffer = [0; 128];
            let (size, from) = socket.recv_from(&mut buffer).unwrap();
            sizes.push(size);
            let read: &[u8] = &[2, 8, 0x2c, 0x60, 1, 0, 0xfa, 0xfa, 4];
            socket
                .send_to(if buffer[1] == 0xf2 { read } else { &buffer[..size] }, from)
                .unwrap();
        }
        sizes
    });
    let mut link = Simulator::connect(address).unwrap();
    assert_eq!(with_session(&mut *link, |s| s.read(2, 0x2c, 1)).unwrap(), [4]);
    assert_eq!(peer.join().unwrap(), [16, 16, 16]);
}

#[test]
fn a_state_needs_the_whole_memory() {
    assert!(State::read(&Default::default()).is_err());
}
