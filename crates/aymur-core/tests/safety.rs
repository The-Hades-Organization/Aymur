mod common;
use aymur_core::{
    Error,
    backup::Store,
    device::with_session,
    memory::{check, dpi_code, dpi_of},
    ops::{self, Light, Mode},
};
use common::{Fake, store};

const LEVEL_3: usize = 0x44 + 12;
const LIGHT_1: usize = 0x449;

fn good(store: &Store) -> (String, Vec<u8>) {
    let mut d = Fake::new();
    let (file, problem) = ops::full_backup(&mut d, store).unwrap();
    assert_eq!(problem, None);
    (file, d.memory)
}

/// The bytes a restore writes and checks.
fn restorable(memory: &[u8]) -> Vec<u8> {
    let mut out = vec![
        memory[0x2c],
        memory[0x32],
        memory[0x34],
        memory[0x36],
        memory[0x38],
        memory[0x3a],
    ];
    // The eighth byte of each light is neither read nor written.
    (0..5).for_each(|p| out.extend(&memory[0x449 + 8 * p..0x450 + 8 * p]));
    for (base, buttons) in [
        (0x42, 0x82),
        (0x102, 0x142),
        (0x1b2, 0x1f2),
        (0x262, 0x2a2),
        (0x312, 0x352),
    ] {
        out.extend(&memory[base..base + 2]);
        for level in 0..5 {
            out.extend(&memory[base + 2 + 6 * level..base + 7 + 6 * level]);
        }
        for o in [0, 4, 8, 12, 16, 20, 28, 40, 44] {
            out.extend(&memory[buttons + o..buttons + o + 4]);
        }
    }
    out
}

#[test]
fn dpi_scale_matches_the_factory_codes() {
    for (dpi, code) in [
        (800, [0x15, 0]),
        (1200, [0x20, 0]),
        (1600, [0x2b, 0]),
        (2400, [0x3f, 0]),
        (7200, [0x30, 2]),
    ] {
        assert_eq!(dpi_code(dpi), Some(code));
        assert_eq!(dpi_of(code), (u32::from(dpi), true));
    }
    assert_eq!(dpi_code(100), Some([3, 0]));
    assert_eq!(dpi_code(4300), Some([115, 0]));
    assert_eq!(dpi_of([0x19, 0]), (937, false));
    for invalid in [0, 50, 150, 4400, 7100, 7300] {
        assert_eq!(dpi_code(invalid), None, "{invalid}");
    }
}

#[test]
fn reading_sends_only_reads_and_closes() {
    let mut d = Fake::new();
    let memory = ops::read_state(&mut d).unwrap();
    assert!(check(&memory).is_ok());
    assert_eq!(memory[&0x45], 0x19);
    assert!(d.log.iter().all(|r| matches!(r[1], 0xf2 | 0xf5)));
    assert_eq!(
        (&d.log[0][..3], &d.log.last().unwrap()[..3]),
        (&[2, 0xf5, 0][..], &[2, 0xf5, 1][..])
    );
}

#[test]
fn replies_from_another_address_or_with_missing_bytes_are_rejected() {
    for break_reply in [
        (|r: &mut Vec<u8>| r[2] ^= 4) as fn(&mut Vec<u8>),
        |r| r[1] = 0xf2,
        |r| r[4] += 1,
        |r| r[6] = 0,
        |r| r.truncate(r.len() - 1),
        |r| r.push(0),
        |r| r.clear(),
    ] {
        let mut d = Fake::new();
        d.on_read = Some(Box::new(move |_, _, r| break_reply(r)));
        assert!(with_session(&mut d, |s| s.read(2, 0x2c, 1)).is_err());
    }
}

#[test]
fn set_dpi_writes_one_level_on_both_axes() {
    let (_dir, store) = store();
    let mut d = Fake::new();
    let base = d.memory.clone();
    let done = ops::set_dpi(&mut d, &store, 0, 2, 2400).unwrap();
    assert_eq!(d.memory[LEVEL_3..LEVEL_3 + 5], [base[LEVEL_3], 0x3f, 0, 0x3f, 0]);
    assert_eq!(
        (&d.memory[..LEVEL_3], &d.memory[LEVEL_3 + 5..]),
        (&base[..LEVEL_3], &base[LEVEL_3 + 5..])
    );
    assert_eq!((d.sent(0xf3).len(), d.commits()), (1, vec![0x10]));
    assert!(!done.unchanged);
    // Undone.
    ops::restore(&mut d, &store, &done.before).unwrap();
    assert_eq!(d.memory, base);
    assert!(ops::set_dpi(&mut d, &store, 0, 1, 1200).unwrap().unchanged);
}

#[test]
fn set_light_sends_the_same_packets_as_the_original_software() {
    let (_dir, store) = store();
    let mut d = Fake::new();
    let base = d.memory.clone();
    let light = Light {
        color: [0, 0xa0, 0xff],
        brightness: Some(2),
        mode: Some(Mode::Fixed),
    };
    ops::set_light(&mut d, &store, 0, &light).unwrap();
    assert_eq!(
        d.memory[LIGHT_1..LIGHT_1 + 7],
        [0, 0xa0, 0xff, 1, base[LIGHT_1 + 4], 2, 2]
    );
    let heads: Vec<_> = d.sent(0xf3).iter().map(|r| r[1..5].to_vec()).collect();
    assert_eq!(heads, [[0xf3, 0x49, 4, 6], [0xf3, 0x4f, 4, 1]]);
    assert_eq!(d.commits(), [4]);
    let mut d = Fake::new();
    ops::set_light(
        &mut d,
        &store,
        0,
        &Light {
            color: [1, 2, 3],
            brightness: None,
            mode: None,
        },
    )
    .unwrap();
    assert_eq!(d.memory[LIGHT_1 + 3..LIGHT_1 + 7], base[LIGHT_1 + 3..LIGHT_1 + 7]);
}

#[test]
fn invalid_requests_write_nothing() {
    let (_dir, store) = store();
    let mut d = Fake::new();
    for (profile, level, dpi) in [(0, 5, 800), (0, 0, 4400), (0, 0, 0)] {
        assert!(matches!(
            ops::set_dpi(&mut d, &store, profile, level, dpi),
            Err(Error::Refused(_))
        ));
    }
    for brightness in [0, 4] {
        let light = Light {
            color: [0; 3],
            brightness: Some(brightness),
            mode: None,
        };
        assert!(matches!(
            ops::set_light(&mut d, &store, 0, &light),
            Err(Error::Refused(_))
        ));
    }
    assert!(
        matches!(ops::set_dpi(&mut d, &store, 1, 0, 800), Err(Error::Stale)),
        "a tela mostra outro perfil"
    );
    assert!(d.sent(0xf3).is_empty() && d.sent(0xf1).is_empty());
}

#[test]
fn unrecognised_state_blocks_writing_and_marks_the_backup() {
    type Edit = fn(&mut Vec<u8>);
    let edits: [(&str, Edit); 9] = [
        ("Y zerado", |m| m[0x47..0x49].fill(0)),
        ("DPI ff", |m| m[0x45] = 0xff),
        ("perfil 7", |m| m[0x2c] = 7),
        ("nível ativo 9", |m| m[0x42] = 9),
        ("nível ativo desligado", |m| m[0x44] = 0),
        ("sem clique esquerdo", |m| m[0x82] = 0),
        ("taxa 3", |m| m[0x32] = 3),
        ("página apagada", |m| m[0x20..0x480].fill(0xff)),
        ("tudo zero", |m| m[0x20..0x480].fill(0)),
    ];
    for (name, edit) in edits {
        let (_dir, store) = store();
        let (file, base) = good(&store);
        let mut d = Fake::new();
        edit(&mut d.memory);
        assert!(ops::set_dpi(&mut d, &store, 0, 1, 1600).is_err(), "{name}");
        assert!(d.sent(0xf3).is_empty(), "{name}");
        let (bad, problem) = ops::full_backup(&mut d, &store).unwrap();
        assert!(problem.is_some(), "{name}");
        assert!(
            matches!(ops::restore(&mut Fake::new(), &store, &bad), Err(Error::Refused(_))),
            "{name}"
        );
        // The good backup recovers it.
        ops::restore(&mut d, &store, &file).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(restorable(&d.memory), restorable(&base), "{name}");
    }
}

#[test]
fn false_success_is_detected() {
    let (_dir, store) = store();
    let mut d = Fake::new();
    d.ignore_writes = true;
    assert!(matches!(
        ops::set_dpi(&mut d, &store, 0, 1, 1300),
        Err(Error::Partial { backup: Some(_), .. })
    ));
    let mut d = Fake::new();
    d.on_write = Some(|m| m[0x82..0x86].fill(0xff));
    assert!(matches!(
        ops::set_dpi(&mut d, &store, 0, 1, 1300),
        Err(Error::Partial { backup: Some(_), .. })
    ));
}

#[test]
fn failure_at_every_step_of_a_write_is_reported() {
    let (_dir, store) = store();
    let mut d = Fake::new();
    let base = d.memory.clone();
    ops::set_dpi(&mut d, &store, 0, 2, 900).unwrap();
    let total = d.calls;
    for step in 1..=total {
        let mut d = Fake::new();
        d.fail_at = Some(step);
        let error = ops::set_dpi(&mut d, &store, 0, 2, 900).expect_err("sucesso falso");
        let wrote = !d.sent(0xf3).is_empty();
        assert!(
            !wrote || matches!(error, Error::Partial { .. }) || step == total,
            "passo {step}: {error:?}"
        );
        let level = &d.memory[LEVEL_3..LEVEL_3 + 5];
        assert!(level == &base[LEVEL_3..LEVEL_3 + 5] || level == [base[LEVEL_3], 24, 0, 24, 0]);
        assert_eq!(d.memory[LEVEL_3 + 5..], base[LEVEL_3 + 5..]);
    }
}

#[test]
fn restore_recovers_from_a_failure_at_every_step() {
    let (_dir, store) = store();
    let (file, base) = good(&store);
    let messy = || {
        let mut d = Fake::new();
        d.memory[0x2c] = 3;
        d.memory[LIGHT_1] ^= 0x55;
        for a in [0x42, 0x102, 0x1b2, 0x262, 0x312] {
            d.memory[a + 15..a + 19].copy_from_slice(&[0x50, 0, 0x50, 0]);
        }
        for a in [0x8e, 0x14e, 0x1fe, 0x2ae, 0x35e] {
            d.memory[a] ^= 1;
        }
        d
    };
    let mut d = messy();
    ops::restore(&mut d, &store, &file).unwrap();
    let total = d.calls;
    for step in 1..=total {
        let mut d = messy();
        d.fail_at = Some(step);
        assert!(
            ops::restore(&mut d, &store, &file).is_err(),
            "sucesso falso no passo {step}"
        );
        d.reset();
        ops::restore(&mut d, &store, &file).unwrap();
        assert_eq!(restorable(&d.memory), restorable(&base), "passo {step}");
        assert_eq!(
            d.commits(),
            [2, 0x10, 0x10, 1, 4, 1, 2, 8],
            "passo {step}: confirma sempre"
        );
    }
}

#[test]
fn unreadable_areas_do_not_block_recovery() {
    let (_dir, store) = store();
    let (file, base) = good(&store);
    let mut d = Fake::new();
    d.memory[0x45] = 0xff;
    d.stall = vec![0x42];
    // It writes what it could not read, but may not say that it checked.
    assert!(matches!(
        ops::restore(&mut d, &store, &file),
        Err(Error::Partial { .. })
    ));
    assert_eq!(restorable(&d.memory), restorable(&base));
    let mut d = Fake::new();
    d.stall = vec![0x478];
    assert_eq!(
        ops::full_backup(&mut d, &store).unwrap().1,
        None,
        "macros não impedem o backup"
    );
}

#[test]
fn unstable_reads_make_the_backup_not_restorable() {
    let (_dir, store) = store();
    let mut d = Fake::new();
    let mut reads = 0;
    d.on_read = Some(Box::new(move |_, a, r| {
        if a == 0x86 {
            reads += 1;
            if reads == 1 {
                r[8] = 0x99;
            }
        }
    }));
    assert!(ops::full_backup(&mut d, &store).unwrap().1.is_some());
}

#[test]
fn compare_lists_the_differences() {
    let (_dir, store) = store();
    let (file, _) = good(&store);
    let mut d = Fake::new();
    assert_eq!(ops::compare(&mut d, &store, &file).unwrap(), []);
    d.memory[0x4b] = 0x23;
    let diff = ops::compare(&mut d, &store, &file).unwrap();
    assert_eq!(
        (diff.len(), diff[0].address, diff[0].backup, diff[0].mouse),
        (1, 0x4b, 0x20, 0x23)
    );
    assert!(d.sent(0xf3).is_empty());
}

#[test]
fn tampered_or_foreign_backups_are_refused_before_touching_the_device() {
    let (_dir, store) = store();
    let (file, _) = good(&store);
    let path = store.dir.join(&file);
    let original: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    type Edit = fn(&mut serde_json::Value);
    let edits: [(&str, Edit); 12] = [
        ("vazio", |c| c["memory"] = serde_json::json!({})),
        ("incompleto", |c| {
            drop(c["memory"].as_object_mut().unwrap().remove("0145"))
        }),
        ("endereço estranho", |c| c["memory"]["002d"] = 1.into()),
        ("valor texto", |c| c["memory"]["0045"] = "x".into()),
        ("valor 256", |c| c["memory"]["0045"] = 256.into()),
        ("níveis desligados", |c| {
            (0..5).for_each(|i| c["memory"][format!("{:04x}", 0x44 + 6 * i)] = 0.into())
        }),
        ("sem clique esquerdo", |c| c["memory"]["0082"] = 0.into()),
        ("do simulador", |c| c["sim"] = true.into()),
        ("outro mouse", |c| c["device"] = "1:2".into()),
        ("versão", |c| c["version"] = 1.into()),
        ("sem marca", |c| drop(c.as_object_mut().unwrap().remove("restorable"))),
        ("marcado como ruim", |c| c["restorable"] = false.into()),
    ];
    for (name, edit) in edits {
        let mut c = original.clone();
        edit(&mut c);
        std::fs::write(&path, c.to_string()).unwrap();
        let mut d = Fake::new();
        assert!(
            matches!(ops::restore(&mut d, &store, &file), Err(Error::Refused(_))),
            "{name}"
        );
        assert_eq!(d.calls, 0, "{name}");
    }
    for name in [
        "../x.json",
        "/etc/passwd",
        "a/b.json",
        "",
        "..",
        "completo.txt",
        "nao-existe-20270101-000000-000000.json",
    ] {
        assert!(store.load(name).is_err(), "{name}");
    }
}

#[test]
fn backups_are_listed_newest_first() {
    let (_dir, store) = store();
    assert_eq!(store.list().unwrap(), []);
    good(&store);
    let done = ops::set_dpi(&mut Fake::new(), &store, 0, 1, 1300).unwrap();
    std::fs::write(store.dir.join("outra-coisa.json"), "{").unwrap();
    std::fs::create_dir(store.dir.join("simulador")).unwrap();
    let list = store.list().unwrap();
    let kinds: Vec<_> = list.iter().map(|e| e.kind.as_str()).collect();
    assert_eq!(kinds, ["depois", "antes-set", "completo"]);
    assert_eq!(list[0].file, done.after.unwrap());
    assert!(
        list.iter()
            .all(|e| e.restorable && e.when.len() == 19 && e.when.as_bytes()[10] == b'T'),
        "{list:?}"
    );
}
