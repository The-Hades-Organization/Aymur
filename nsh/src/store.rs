//! What the window shows and what it asks of the mouse. Screens read the signals and call the methods.

use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
};

use aymur_core::{
    Error, Result,
    backup::{Entry, Store as Folder},
    desk::{Desk, Done},
    lang::{self, Lang, Words},
    link::{Mouse, Simulator},
    ops::Light,
    panel::{self, LightEdit},
    sample::Sample,
    state::{Level, Profile, State},
    words,
};
use nsh_core::prelude::*;

/// The tab after the five profiles.
pub const COMPARE: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    Dpi(u16),
    Light(Light),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    Reading,
    NoMouse,
    NoAccess,
    Ready,
    Pending(Change),
    Writing(Change),
    /// It may have stopped midway. Without a change, it was a restore.
    Broken {
        change: Option<Change>,
        backup: Option<String>,
    },
    Blocked(Words),
    Trouble {
        title: Words,
        detail: Words,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Compare,
    Restore,
}

/// What covers the bottom of the window for a moment, over the phase.
#[derive(Clone, Debug, PartialEq)]
pub enum Over {
    Busy {
        title: Words,
        detail: Words,
        /// It writes: the cable has to stay.
        careful: bool,
    },
    Ask(Ask, Vec<Entry>),
    Said {
        title: Words,
        detail: Words,
    },
    Kept,
}

/// A write that was checked and still has to survive a replug.
#[derive(Clone, Debug, PartialEq)]
pub struct Proof {
    pub title: Words,
    pub note: Words,
    pub after: Option<String>,
}

/// `Copy`: closures capture it as they do a signal.
#[derive(Clone, Copy)]
pub struct Store {
    pub lang: Signal<Lang>,
    pub mouse: Signal<Option<State>>,
    pub tab: Signal<usize>,
    /// The level being changed.
    pub level: Signal<usize>,
    pub phase: Signal<Phase>,
    pub over: Signal<Option<Over>>,
    pub proof: Signal<Option<Proof>>,
    /// The file chosen in an [`Ask`].
    pub file: Signal<String>,
    desk: Stored<Arc<Desk>>,
    /// The window: a task ends with its owner, and the button that starts a write goes away during it.
    owner: Stored<Owner>,
}

static ASKED: Mutex<BTreeMap<&'static str, String>> = Mutex::new(BTreeMap::new());
static GIVEN: Mutex<Option<Desk>> = Mutex::new(None);

/// What the tests ask of the next app they open, in place of its environment.
pub fn ask(name: &'static str, value: &str) {
    ASKED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(name, value.to_owned());
}

/// The mouse of the next app a test opens.
pub fn give(desk: Desk) {
    *GIVEN.lock().unwrap_or_else(PoisonError::into_inner) = Some(desk);
}

fn asked(name: &'static str) -> Option<String> {
    let given = ASKED.lock().unwrap_or_else(PoisonError::into_inner).get(name).cloned();
    given.or_else(|| std::env::var(name).ok())
}

/// `AYMUR_SAMPLE=1` is a mouse made up, `AYMUR_SIM=127.0.0.1:22800` a simulator. Their backups stay apart.
fn desk() -> Desk {
    if let Some(desk) = GIVEN.lock().unwrap_or_else(PoisonError::into_inner).take() {
        return desk;
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    // The folder of `m602-dpi`, whose backups are the same.
    let dir = asked("AYMUR_DATA").map_or_else(|| home.join("m602-dpi-backups"), PathBuf::from);
    let apart = Folder {
        dir: dir.join("simulador"),
        sim: true,
    };
    if asked("AYMUR_SAMPLE").is_some() {
        let mouse = Sample::default();
        return Desk {
            connect: Box::new(move || Ok(Box::new(mouse.clone()))),
            store: apart,
        };
    }
    if let Some(address) = asked("AYMUR_SIM") {
        let connect = move || match address.parse() {
            Ok(address) => Simulator::connect(address),
            Err(_) => Err(Error::Refused(words!(
                "Invalid AYMUR_SIM: {address}",
                "AYMUR_SIM inválido: {address}"
            ))),
        };
        return Desk {
            connect: Box::new(connect),
            store: apart,
        };
    }
    Desk {
        connect: Box::new(Mouse::connect),
        store: Folder { dir, sim: false },
    }
}

/// Where the chosen language is kept.
fn language_file() -> PathBuf {
    let home = || std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let config = || std::env::var_os("XDG_CONFIG_HOME").filter(|dir| !dir.is_empty());
    asked("AYMUR_CONFIG")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            config()
                .map_or_else(|| home().join(".config"), PathBuf::from)
                .join("aymur")
        })
        .join("language")
}

fn language() -> Lang {
    let system = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(asked)
        .find(|code| !code.is_empty());
    lang::choose(
        asked("AYMUR_LANG").as_deref(),
        lang::load(&language_file()),
        system.as_deref(),
    )
}

pub fn store() -> Store {
    use_context::<Store>().expect("the window provides the store")
}

impl Store {
    pub fn open() -> Self {
        let tab = asked("AYMUR_TAB")
            .and_then(|tab| tab.parse().ok())
            .filter(|tab| *tab <= COMPARE);
        let store = Self {
            lang: signal(language()),
            mouse: signal(None),
            tab: signal(0),
            level: signal(0),
            phase: signal(Phase::Reading),
            over: signal(None),
            proof: signal(None),
            file: signal(String::new()),
            desk: stored(Arc::new(desk())),
            owner: stored(Owner::current()),
        };
        set_color_scheme(match asked("AYMUR_APPEARANCE").as_deref() {
            Some("dark") => nsh_core::element::Appearance::Dark,
            Some("light") => nsh_core::element::Appearance::Light,
            _ => nsh_core::element::Appearance::System,
        });
        store.read_to(tab);
        store
    }

    // The words, in the language of the window.

    pub fn t(self, en: &'static str, pt: &'static str) -> &'static str {
        match self.lang.get() {
            Lang::English => en,
            Lang::Portuguese => pt,
        }
    }

    pub fn tr(self, words: &Words) -> String {
        words.get(self.lang.get()).to_owned()
    }

    /// Only the screen changes: it can be done at any time, also during a write.
    pub fn speak(self, lang: Lang) {
        self.lang.set(lang);
        if let Err(error) = lang::save(&language_file(), lang) {
            log::error!("the language was not saved: {error}");
        }
    }

    // What the screens show.

    pub fn active(self) -> usize {
        self.mouse
            .with(|mouse| mouse.as_ref().and_then(|m| m.active).unwrap_or(0).into())
    }

    pub fn profile<T>(self, number: usize, see: impl FnOnce(&Profile) -> T) -> Option<T> {
        self.mouse.with(|mouse| mouse.as_ref()?.profiles.get(number).map(see))
    }

    pub fn level_of(self, profile: usize, level: usize) -> Level {
        self.profile(profile, |p| p.levels[level]).unwrap_or(Level {
            on: false,
            dpi: 0,
            exact: false,
        })
    }

    pub fn change(self) -> Option<Change> {
        self.phase.with(|phase| match phase {
            Phase::Pending(change) | Phase::Writing(change) => Some(*change),
            Phase::Broken { change, .. } => *change,
            _ => None,
        })
    }

    /// The light of a profile, with the change not written yet.
    pub fn light_of(self, profile: usize) -> Option<Light> {
        match self.change() {
            Some(Change::Light(light)) if profile == self.active() => Some(light),
            _ => self.profile(profile, |p| p.light),
        }
    }

    pub fn working(self) -> bool {
        matches!(self.over.get(), Some(Over::Busy { .. })) || matches!(self.phase.get(), Phase::Writing(_))
    }

    fn can_change(self) -> bool {
        self.tab.get() == self.active()
            && !matches!(self.over.get(), Some(Over::Busy { .. } | Over::Ask(..)))
            && matches!(self.phase.get(), Phase::Ready | Phase::Pending(_))
    }

    /// One kind of change at a time.
    pub fn can_change_dpi(self) -> bool {
        self.can_change() && !matches!(self.change(), Some(Change::Light(_)))
    }

    pub fn can_change_light(self) -> bool {
        self.can_change() && !matches!(self.change(), Some(Change::Dpi(_)))
    }

    pub fn can_use_backups(self) -> bool {
        self.phase.get() == Phase::Ready && !matches!(self.over.get(), Some(Over::Busy { .. } | Over::Ask(..)))
    }

    // What a person does.

    pub fn go(self, tab: usize) {
        if !self.working() && self.mouse.with(Option::is_some) {
            self.tab.set(tab);
        }
    }

    fn rest(self, change: Option<Change>) {
        self.over.set(None);
        self.phase.set(change.map_or(Phase::Ready, Phase::Pending));
    }

    pub fn choose_level(self, level: usize) {
        if self.can_change_dpi() && self.change().is_none() {
            self.over.set(None);
            self.level.set(level);
        }
    }

    pub fn change_dpi(self, dpi: u16) {
        if self.can_change_dpi() {
            let same = self.level_of(self.active(), self.level.get()).dpi == u32::from(dpi);
            self.rest((!same).then_some(Change::Dpi(dpi)));
        }
    }

    pub fn step_dpi(self, up: bool) {
        self.change_dpi(panel::step(self.dpi(), up));
    }

    /// The DPI on screen: the one to write, or the one the mouse has.
    pub fn dpi(self) -> u32 {
        match self.change() {
            Some(Change::Dpi(dpi)) => dpi.into(),
            _ => self.level_of(self.active(), self.level.get()).dpi,
        }
    }

    pub fn change_light(self, edit: LightEdit) {
        let stored = self.profile(self.active(), |p| p.light);
        if let (true, Some(stored)) = (self.can_change_light(), stored) {
            let pending = self.light_of(self.active());
            self.rest(panel::change_light(&stored, pending.as_ref(), edit).map(Change::Light));
        }
    }

    pub fn undo(self) {
        self.rest(None);
    }

    pub fn close(self) {
        self.over.set(None);
    }

    // What is asked of the mouse.

    fn run<T: Send + 'static>(
        self,
        work: impl FnOnce(&Desk) -> Result<T> + Send + 'static,
        done: impl FnOnce(T) + 'static,
    ) {
        let desk = self.desk.get();
        self.owner.get().run(|| {
            spawn(async move {
                match blocking(move || work(&desk)).await {
                    Ok(Ok(answer)) => done(answer),
                    Ok(Err(error)) => self.fail(error),
                    Err(error) => self.fail(Error::Partial {
                        message: words!("The task failed: {error}", "A tarefa falhou: {error}"),
                        backup: None,
                    }),
                }
            })
        });
    }

    fn busy(self, title: Words, detail: Words) {
        self.over.set(Some(Over::Busy {
            title,
            detail,
            careful: false,
        }));
    }

    fn say(self, title: Words, detail: Words) {
        self.over.set(Some(Over::Said { title, detail }));
    }

    pub fn read(self) {
        self.read_to(None);
    }

    fn read_to(self, tab: Option<usize>) {
        self.over.set(None);
        self.proof.set(None);
        self.phase.set(Phase::Reading);
        self.run(Desk::state, move |state| {
            let problem = state.problem.clone();
            self.mouse.set(Some(state));
            let active = self.active();
            self.tab.set(tab.unwrap_or(active));
            self.level
                .set(self.profile(active, |p| p.level).flatten().unwrap_or(0).into());
            self.phase.set(problem.map_or(Phase::Ready, Phase::Blocked));
        });
    }

    fn done(self, done: Done, title: Words) {
        self.mouse.set(Some(done.state));
        self.rest(None);
        if done.unchanged {
            self.say(
                words!("The mouse was already like this", "O mouse já estava assim"),
                words!("No value had to change.", "Nenhum valor precisou mudar."),
            );
        } else {
            self.proof.set(Some(Proof {
                title,
                note: Words::join(done.warnings, ". "),
                after: done.after,
            }));
        }
    }

    pub fn write(self) {
        let Phase::Pending(change) = self.phase.get() else {
            return;
        };
        let (profile, level) = (self.active(), self.level.get());
        self.tab.set(profile);
        self.proof.set(None);
        self.over.set(None);
        self.phase.set(Phase::Writing(change));
        // Both are below five.
        let (profile, level) = (profile as u8, level as u8);
        let work = move |desk: &Desk| match change {
            Change::Dpi(dpi) => desk.set_dpi(profile, level, dpi),
            Change::Light(light) => desk.set_light(profile, &light),
        };
        self.run(work, move |done| {
            self.done(done, words!("Written and checked", "Gravado e conferido"))
        });
    }

    pub fn prove(self) {
        let Some(after) = self.proof.with(|proof| proof.as_ref()?.after.clone()) else {
            return;
        };
        self.busy(
            words!("Comparing", "Comparando"),
            words!("Reading the mouse.", "Lendo o mouse."),
        );
        self.run(
            move |desk| desk.compare(&after),
            move |differences| {
                self.proof.set(None);
                if differences.is_empty() {
                    self.over.set(Some(Over::Kept));
                } else {
                    self.over.set(None);
                    let detail =
                        words!("Different: ", "Diferente: ") + panel::differences_text(&differences) + Words::same(".");
                    self.phase.set(Phase::Trouble {
                        title: words!("The change did not stay in the mouse", "A mudança não ficou no mouse"),
                        detail,
                    });
                }
            },
        );
    }

    pub fn back_up(self) {
        self.busy(
            words!("Saving a backup", "Salvando backup"),
            words!("It takes a few seconds.", "Leva alguns segundos."),
        );
        self.run(Desk::backup, move |problem| match problem {
            None => self.say(words!("Backup saved", "Backup salvo"), Words::default()),
            Some(problem) => self.say(
                words!(
                    "Backup saved, but it cannot be restored",
                    "Backup salvo, mas não dá para restaurar"
                ),
                problem,
            ),
        });
    }

    pub fn ask_backup(self, ask: Ask) {
        self.busy(words!("Reading the backups", "Lendo os backups"), Words::default());
        self.run(Desk::backups, move |mut entries| {
            entries.retain(|entry| entry.restorable || ask == Ask::Compare);
            match entries.first() {
                None => self.say(
                    words!("No backup available", "Nenhum backup disponível"),
                    Words::default(),
                ),
                Some(first) => {
                    self.file.set(first.file.clone());
                    self.over.set(Some(Over::Ask(ask, entries)));
                }
            }
        });
    }

    pub fn answer(self, ask: Ask) {
        let file = self.file.get();
        match ask {
            Ask::Restore => self.restore(
                file,
                words!("Backup restored and checked", "Backup restaurado e conferido"),
            ),
            Ask::Compare => {
                self.busy(
                    words!("Comparing with the backup", "Comparando com o backup"),
                    words!("Reading the mouse.", "Lendo o mouse."),
                );
                self.run(
                    move |desk| desk.compare(&file),
                    move |differences| match differences.is_empty() {
                        true => self.say(words!("Same as the backup", "Igual ao backup"), Words::default()),
                        false => self.say(
                            words!("Different from the backup", "Diferente do backup"),
                            panel::differences_text(&differences) + Words::same("."),
                        ),
                    },
                );
            }
        }
    }

    pub fn restore(self, file: String, title: Words) {
        self.tab.set(self.active());
        self.proof.set(None);
        self.over.set(Some(Over::Busy {
            title: words!("Do not unplug the cable", "Não desconecte o cabo"),
            detail: words!("Restoring the five profiles.", "Restaurando os cinco perfis."),
            careful: true,
        }));
        self.run(move |desk| desk.restore(&file), move |done| self.done(done, title));
    }

    fn fail(self, error: Error) {
        let change = self.change();
        self.over.set(None);
        let message = error.words();
        self.phase.set(match error {
            // Between unplugging and plugging, the proof waits.
            Error::Missing if self.proof.with(Option::is_some) => {
                return self.say(
                    words!("Mouse not found", "Mouse não encontrado"),
                    words!(
                        "Plug the cable back in and compare again.",
                        "Reconecte o cabo e compare de novo."
                    ),
                );
            }
            Error::Missing => Phase::NoMouse,
            Error::Permission => Phase::NoAccess,
            Error::Partial { backup, .. } => Phase::Broken { change, backup },
            Error::Refused(_) => Phase::Blocked(message),
            Error::Busy => Phase::Trouble {
                title: words!(
                    "Another program is using the mouse",
                    "O mouse está em uso por outro programa"
                ),
                detail: words!("Close it and read again.", "Feche-o e leia de novo."),
            },
            Error::Stale => Phase::Trouble {
                title: words!("The mouse changed since the reading", "O mouse mudou desde a leitura"),
                detail: words!("Read again before writing.", "Leia de novo antes de gravar."),
            },
            Error::Io(_) => Phase::Trouble {
                title: words!("The operation failed", "A operação falhou"),
                detail: message,
            },
        });
    }
}
