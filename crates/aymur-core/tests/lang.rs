use aymur_core::{
    Error,
    lang::{Lang, Words, choose, load, save},
    ops::{Light, Mode},
    panel, sample,
    state::{State, place},
    words,
};

#[test]
fn a_language_has_a_code() {
    for (code, lang) in [
        ("en", Some(Lang::English)),
        ("en_US.UTF-8", Some(Lang::English)),
        ("pt-BR\n", Some(Lang::Portuguese)),
        ("pt_BR.UTF-8", Some(Lang::Portuguese)),
        ("PT", Some(Lang::Portuguese)),
        ("ptolemy", None),
        ("C", None),
        ("", None),
    ] {
        assert_eq!(Lang::from_code(code), lang, "{code:?}");
    }
    for lang in Lang::ALL {
        assert_eq!(Lang::from_code(lang.code()), Some(lang));
    }
}

#[test]
fn the_first_answer_wins() {
    let pick = |asked, saved, system| choose(asked, saved, system);
    assert_eq!(pick(Some("en"), Some(Lang::Portuguese), Some("pt_BR")), Lang::English);
    assert_eq!(pick(None, Some(Lang::English), Some("pt_BR")), Lang::English);
    assert_eq!(pick(None, None, Some("pt_BR.UTF-8")), Lang::Portuguese);
    assert_eq!(pick(Some("klingon"), None, Some("de_DE")), Lang::English);
    assert_eq!(pick(None, None, None), Lang::English);
}

#[test]
fn the_choice_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("new/aymur/language");
    assert_eq!(load(&file), None);
    for lang in Lang::ALL {
        save(&file, lang).unwrap();
        assert_eq!(load(&file), Some(lang));
    }
    std::fs::write(&file, "?").unwrap();
    assert_eq!(load(&file), None);
}

#[test]
fn words_come_in_both_languages() {
    let level = 2;
    let both = words!("Level {level}", "Nível {level}") + words!(" is off", " está desligado");
    assert_eq!(both.get(Lang::English), "Level 2 is off");
    assert_eq!(both.get(Lang::Portuguese), "Nível 2 está desligado");
    assert_eq!(
        Words::join([both.clone(), Words::same("x")], "; ").en,
        "Level 2 is off; x"
    );
    assert!(Words::default().is_empty());
}

#[test]
fn the_screen_speaks_english() {
    let light = |mode| Light {
        color: [255, 102, 0],
        brightness: Some(3),
        mode,
    };
    assert_eq!(panel::light_text(&light(Some(Mode::Fixed))).en, "ff6600 fixed");
    assert_eq!(panel::light_text(&light(None)).en, "unknown mode");
    assert_eq!(panel::mode_name(Some(Mode::Rainbow)).en, "Rainbow");
    assert_eq!(panel::when_text("2027-01-01T19:17:41").en, "2027-01-01, 19:17");
    assert_eq!(panel::kind_text("antes-set").en, "before writing");
    assert_eq!(place(0x4b).en, "DPI of profile 1, level 2");
    assert_eq!(place(0x478).en, "macros");
}

#[test]
fn what_is_read_from_the_mouse_comes_in_both_languages() {
    let mut bytes = sample::memory();
    bytes[0x82..0x86].copy_from_slice(&[0x77, 1, 2, 3]);
    bytes[0x2c] = 7;
    let memory = (0..=u16::MAX).zip(bytes).collect();
    let state = State::read(&memory).unwrap();
    assert_eq!(
        state.problem.unwrap(),
        words!("Unexpected active profile: 7", "Perfil ativo inesperado: 7")
    );
    assert_eq!(state.profiles[0].buttons[0].en, "Unknown (77010203)");
    assert_eq!(state.profiles[0].buttons[3].en, "Forward");
}

#[test]
fn errors_come_in_both_languages_and_logs_in_english() {
    for error in [
        Error::Missing,
        Error::Permission,
        Error::Busy,
        Error::Stale,
        Error::Refused(words!("No", "Não")),
    ] {
        let words = error.words();
        assert_ne!(words.en, words.pt);
        assert_eq!(error.to_string(), words.en);
    }
}
