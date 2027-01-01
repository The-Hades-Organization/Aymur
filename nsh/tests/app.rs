//! The app without a screen: what a person does, and what is left in the mouse.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use aymur_core::{Error, backup::Store, desk::Desk, device::Transport, sample::Sample};
use nsh_core::geometry::{px, size};
use nsh_core::platform::{Idiom, Os};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

type Fault = Arc<Mutex<Option<fn() -> Error>>>;

/// Goes wrong right after the first write, once.
struct Breaks(Sample, Arc<Mutex<bool>>);

impl Transport for Breaks {
    fn send(&mut self, report: &[u8]) -> std::io::Result<()> {
        let mut armed = self.1.lock().unwrap();
        if *armed && report[1] == 0xf1 {
            *armed = false;
            return Err(std::io::Error::other("cabo"));
        }
        self.0.send(report)
    }
    fn get(&mut self, id: u8, size: usize) -> std::io::Result<Vec<u8>> {
        self.0.get(id, size)
    }
    fn pause(&mut self, _time: std::time::Duration) {}
}

struct Open {
    app: Headless,
    mouse: Sample,
    fault: Fault,
    breaks: Arc<Mutex<bool>>,
    _folder: tempfile::TempDir,
    _turn: MutexGuard<'static, ()>,
}

impl Open {
    fn new() -> Self {
        Self::with(None, "pt-BR")
    }

    fn with(first: Option<fn() -> Error>, lang: &str) -> Self {
        let turn = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
        let folder = tempfile::tempdir().unwrap();
        let (mouse, fault, breaks) = (Sample::default(), Fault::default(), Arc::new(Mutex::new(false)));
        *fault.lock().unwrap() = first;
        let (link, wrong, armed) = (mouse.clone(), fault.clone(), breaks.clone());
        aymur::ask("AYMUR_LANG", lang);
        aymur::ask("AYMUR_CONFIG", folder.path().join("config").to_str().unwrap());
        aymur::give(Desk {
            connect: Box::new(move || match *wrong.lock().unwrap() {
                Some(error) => Err(error()),
                None => Ok(Box::new(Breaks(link.clone(), armed.clone()))),
            }),
            store: Store {
                dir: folder.path().join("backups"),
                sim: true,
            },
        });
        let mut config = EngineConfig::new(Root::of::<aymur::App>());
        config.viewport = size(px(1100.0), px(720.0));
        config.environment.os = Os::Linux;
        config.environment.idiom = Idiom::Desktop;
        let app = Headless::start(config).unwrap();
        Self {
            app,
            mouse,
            fault,
            breaks,
            _folder: folder,
            _turn: turn,
        }
    }

    fn see(&mut self, words: &str) {
        if let Err(error) = self.app.wait_for(&format!("text:{words}")) {
            panic!("{error}\n{:?}", self.app.screen().texts());
        }
    }

    fn press(&mut self, what: &str) {
        self.app.wait_for(what).unwrap();
        self.app.press(what).unwrap();
    }

    fn shows(&self, words: &str) -> bool {
        self.app.screen().texts().iter().any(|text| text.contains(words))
    }

    fn memory(&self) -> Vec<u8> {
        self.mouse.with(|memory| memory.clone())
    }
}

#[test]
fn a_level_is_written_and_proved() {
    let mut open = Open::new();
    open.see("DPI do perfil 1");
    open.press("label:Nível 2");
    open.press("label:Aumentar o DPI");
    open.see("Nível 2: de 1200 para 1300");
    open.press("text:Gravar no mouse");
    open.see("Gravado e conferido");
    assert_eq!(open.memory()[0x4b..0x4f], [0x23, 0, 0x23, 0]);
    open.press("text:Já reconectei, comparar");
    open.see("A mudança ficou no mouse");
}

#[test]
fn a_color_brings_the_mode_that_shows_it() {
    let mut open = Open::new();
    open.press("label:Mudar a luz");
    open.press("label:Azul");
    open.see("Luz: 0000ff fixa");
    open.press("text:Gravar no mouse");
    open.see("Gravado e conferido");
    assert_eq!(open.memory()[0x449..0x450], [0, 0, 255, 1, 8, 2, 3]);
}

#[test]
fn undo_leaves_the_mouse_alone() {
    let mut open = Open::new();
    let before = open.memory();
    open.press("label:Diminuir o DPI");
    open.see("Nível 1: de ~937 para 900");
    open.press("text:Desfazer");
    open.see("Nada a gravar");
    assert_eq!(open.memory(), before);
}

#[test]
fn other_profiles_are_only_shown() {
    let mut open = Open::new();
    open.see("DPI do perfil 1");
    open.press("label:Perfil 2");
    open.see("DPI do perfil 2");
    open.see("Só leitura: o perfil ativo é o 1");
    assert!(!open.shows("Mais"));
    open.press("label:Comparar perfis");
    open.see("Taxa de envio");
    open.see("1000 Hz");
}

#[test]
fn each_failure_says_what_to_do() {
    for (fault, words, retry) in [
        (
            (|| Error::Missing) as fn() -> Error,
            "Mouse não encontrado",
            "text:Procurar de novo",
        ),
        (
            || Error::Permission,
            "Sem permissão para ler o mouse",
            "text:Tentar de novo",
        ),
        (
            || Error::Busy,
            "O mouse está em uso por outro programa",
            "text:Ler de novo",
        ),
    ] {
        let mut open = Open::with(Some(fault), "pt-BR");
        open.see(words);
        *open.fault.lock().unwrap() = None;
        open.press(retry);
        open.see("DPI do perfil 1");
    }
}

#[test]
fn a_write_cut_short_can_be_restored() {
    let mut open = Open::new();
    let before = open.memory();
    open.press("label:Aumentar o DPI");
    *open.breaks.lock().unwrap() = true;
    open.press("text:Gravar no mouse");
    open.see("A gravação parou no meio");
    assert_ne!(open.memory(), before);
    open.press("text:Restaurar estado salvo");
    open.see("Estado salvo restaurado e conferido");
    assert_eq!(open.memory(), before);
}

#[test]
fn a_backup_is_made_compared_and_restored() {
    let mut open = Open::new();
    open.see("DPI do perfil 1");
    let before = open.memory();
    open.press("label:Backup");
    open.press("text:Salvar backup");
    open.see("Backup salvo");
    open.mouse.with(|memory| memory[0x449] = 0x10);
    open.press("label:Backup");
    open.press("text:Comparar com backup");
    open.press("label:Comparar com o backup escolhido");
    open.see("Diferente do backup");
    open.see("luz do perfil 1.");
    open.press("label:Backup");
    open.press("text:Restaurar backup");
    open.see("Restaurar qual backup?");
    open.press("label:Restaurar o backup escolhido");
    open.see("Backup restaurado e conferido");
    assert_eq!(open.memory(), before);
}

#[test]
fn a_mouse_it_does_not_understand_is_not_written() {
    let mut open = Open::new();
    open.see("DPI do perfil 1");
    open.mouse.with(|memory| memory[0x44] = 9);
    open.press("label:Aumentar o DPI");
    open.press("text:Gravar no mouse");
    open.see("Gravação bloqueada");
    open.press("text:Ler de novo");
    open.see("Gravação bloqueada");
}

#[test]
fn the_same_is_done_in_english() {
    let mut open = Open::with(None, "en");
    open.see("DPI of profile 1");
    open.press("label:Level 2");
    open.press("label:Raise the DPI");
    open.see("Level 2: from 1200 to 1300");
    open.press("text:Write to the mouse");
    open.see("Written and checked");
    open.press("text:It is back in, compare");
    open.see("The change stayed in the mouse");
    open.press("label:Compare profiles");
    open.see("Polling rate");
    open.see("Middle click");
}

#[test]
fn the_language_changes_at_once_and_is_kept() {
    let mut open = Open::new();
    open.see("DPI do perfil 1");
    open.press("label:Aumentar o DPI");
    open.see("Nível 1: de ~937 para 1000");
    open.press("label:Idioma");
    open.press("text:English");
    // What was under way goes on, in the other language.
    open.see("Level 1: from ~937 to 1000");
    open.see("DPI of profile 1");
    open.see("Compare");
    open.press("label:Language");
    open.see("Português");
    for word in ["Nível", "Gravar", "Perfil", "Desfazer", "Luz"] {
        assert!(!open.shows(word), "{word}: {:?}", open.app.screen().texts());
    }
    let kept = std::fs::read_to_string(open._folder.path().join("config/language")).unwrap();
    assert_eq!(kept, "en\n");
}
