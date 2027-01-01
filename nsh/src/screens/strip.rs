//! The bottom of the window: what will be written, what was proved, and what to do next.

use aymur_core::lang::Words;
use aymur_core::ops::Mode;
use aymur_core::panel::{kind_text, level_text, light_text, mode_name, when_text};
use aymur_core::words;
use nsh_base::SelectItem;
use nsh_core::prelude::*;

use super::light::swatch;
use crate::store::{Ask, Change, Over, Phase, Store};
use crate::ui::{Action, Icon, action, body, choose, icon, list_box, paint, quiet, row, title};

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Done,
    Now,
    Failed,
    Missing,
}

const STEPS: [(&str, &str); 4] = [
    ("Saved", "Salvo"),
    ("Written", "Gravado"),
    ("Checked", "Conferido"),
    ("Kept after replugging", "Mantido ao reconectar"),
];

#[derive(Default)]
struct Strip {
    /// The color under it, when it asks for care.
    tone: Option<&'static str>,
    color: Option<[u8; 3]>,
    title: Words,
    detail: Words,
    steps: Option<[Step; 4]>,
    actions: Vec<Action>,
    ask: Option<AnyElement>,
}

pub fn strip(store: Store) -> impl IntoElement {
    dynamic(move || {
        let (over, phase, proof) = (store.over.get(), store.phase.get(), store.proof.get());
        let _ = (store.level.get(), store.mouse.with(Option::is_some), store.lang.get());
        untracked(|| match (over, phase) {
            (Some(over), _) => covering(store, over),
            (None, Phase::Pending(change)) => pending(store, change),
            (None, Phase::Writing(change)) => Strip {
                tone: Some("pending"),
                title: words!("Do not unplug the cable", "Não desconecte o cabo"),
                detail: match change {
                    Change::Dpi(_) => {
                        let level = store.level.get() + 1;
                        words!("Writing level {level}.", "Gravando o nível {level}.")
                    }
                    Change::Light(_) => words!("Writing the light.", "Gravando a luz."),
                },
                steps: Some([Step::Now, Step::Now, Step::Now, Step::Missing]),
                ..Default::default()
            },
            (None, Phase::Broken { change, backup }) => broken(store, change, backup),
            (None, Phase::Blocked(problem)) => Strip {
                tone: Some("danger"),
                title: words!("Writing is blocked", "Gravação bloqueada"),
                detail: problem + words!(". Nothing was written.", ". Nada foi gravado."),
                actions: vec![again(store)],
                ..Default::default()
            },
            (None, Phase::Trouble { title, detail }) => Strip {
                tone: Some("danger"),
                title,
                detail,
                actions: vec![again(store)],
                ..Default::default()
            },
            (None, _) => match proof {
                Some(proof) => Strip {
                    title: proof.title,
                    detail: {
                        let next = words!(
                            "To prove that it stayed in the mouse, unplug it, plug it back in and compare.",
                            "Para provar que ficou no mouse, desconecte, reconecte e compare."
                        );
                        match proof.note.is_empty() {
                            true => next,
                            false => proof.note + Words::same(". ") + next,
                        }
                    },
                    steps: Some([Step::Done, Step::Done, Step::Done, Step::Missing]),
                    actions: proof
                        .after
                        .map(|_| {
                            action(
                                store.t("It is back in, compare", "Já reconectei, comparar"),
                                move || store.prove(),
                            )
                            .primary()
                            .icon(Icon::Swap)
                        })
                        .into_iter()
                        .collect(),
                    ..Default::default()
                },
                None => Strip::default(),
            },
        })
        .build(store)
    })
}

fn again(store: Store) -> Action {
    action(store.t("Read again", "Ler de novo"), move || store.read())
        .primary()
        .icon(Icon::Search)
}

fn close(store: Store, label: &'static str) -> Action {
    action(label, move || store.close()).icon(Icon::Close)
}

fn pending(store: Store, change: Change) -> Strip {
    let active = store.active();
    let level = store.level.get();
    let now = store.level_of(active, level);
    let mut strip = Strip {
        tone: Some("pending"),
        detail: words!(
            "About 2 seconds. Do not unplug the cable.",
            "Cerca de 2 segundos. Não desconecte o cabo."
        ),
        steps: Some([Step::Missing; 4]),
        actions: vec![
            action(store.t("Undo", "Desfazer"), move || store.undo()).icon(Icon::Close),
            action(store.t("Write to the mouse", "Gravar no mouse"), move || store.write())
                .primary()
                .icon(Icon::Save),
        ],
        ..Default::default()
    };
    match change {
        Change::Dpi(dpi) => {
            let (level, before) = (level + 1, level_text(&now));
            strip.title = words!(
                "Level {level}: from {before} to {dpi}",
                "Nível {level}: de {before} para {dpi}"
            );
            if !now.on {
                strip.detail = words!(
                    "This level is off: no effect until it is turned on. ",
                    "Nível desligado: sem efeito até ser ligado. "
                ) + strip.detail;
            }
        }
        Change::Light(light) => {
            let stored = store.profile(active, |p| p.light).unwrap_or(light);
            let colored = light.mode.is_some_and(Mode::uses_color);
            strip.color = colored.then_some(light.color);
            strip.title = words!("Light: ", "Luz: ") + light_text(&light);
            if let (true, Some(brightness)) = (light.brightness != stored.brightness, light.brightness) {
                strip.title = strip.title + words!(", brightness {brightness}", ", brilho {brightness}");
            }
            if colored && !stored.mode.is_some_and(Mode::uses_color) {
                strip.detail = words!("Replaces the mode ", "Substitui o modo ")
                    + mode_name(stored.mode)
                    + Words::same(". ")
                    + strip.detail;
            }
        }
    }
    strip
}

fn broken(store: Store, change: Option<Change>, backup: Option<String>) -> Strip {
    let what = match change {
        Some(Change::Dpi(_)) => {
            let level = store.level.get() + 1;
            words!("Level {level} may be wrong. ", "O nível {level} pode estar errado. ")
        }
        Some(Change::Light(_)) => words!("The light may be wrong. ", "A luz pode estar errada. "),
        None => words!(
            "The mouse may hold wrong data. ",
            "O mouse pode estar com dados errados. "
        ),
    };
    Strip {
        tone: Some("danger"),
        title: words!("The write stopped midway", "A gravação parou no meio"),
        detail: what + words!("Do not unplug the cable.", "Não desconecte o cabo."),
        steps: backup
            .as_ref()
            .map(|_| [Step::Done, Step::Failed, Step::Missing, Step::Missing]),
        actions: vec![match backup {
            Some(file) => action(
                store.t("Restore the saved state", "Restaurar estado salvo"),
                move || {
                    store.restore(
                        file.clone(),
                        words!(
                            "Saved state restored and checked",
                            "Estado salvo restaurado e conferido"
                        ),
                    );
                },
            )
            .primary()
            .icon(Icon::Undo),
            None => again(store),
        }],
        ..Default::default()
    }
}

fn covering(store: Store, over: Over) -> Strip {
    match over {
        Over::Busy { title, detail, careful } => Strip {
            tone: careful.then_some("pending"),
            title,
            detail,
            ..Default::default()
        },
        Over::Said { title, detail } => Strip {
            title,
            detail,
            actions: vec![close(store, store.t("Close", "Fechar"))],
            ..Default::default()
        },
        Over::Kept => Strip {
            title: words!("The change stayed in the mouse", "A mudança ficou no mouse"),
            steps: Some([Step::Done; 4]),
            actions: vec![close(store, store.t("Close", "Fechar"))],
            ..Default::default()
        },
        Over::Ask(ask, entries) => {
            let name = |file: &str| {
                let entry = entries.iter().find(|entry| entry.file == file);
                entry
                    .map(|e| store.tr(&(when_text(&e.when) + Words::same(", ") + kind_text(&e.kind))))
                    .unwrap_or_default()
            };
            let names: Vec<(String, String)> = entries.iter().map(|e| (e.file.clone(), name(&e.file))).collect();
            let listed = names.clone();
            let shown = move || {
                let file = store.file.get();
                names
                    .iter()
                    .find(|(known, _)| *known == file)
                    .map(|(_, name)| name.clone())
                    .unwrap_or_default()
                    .into()
            };
            let (title, detail, label, said, glyph) = match ask {
                Ask::Compare => (
                    words!("Compare with which backup?", "Comparar com qual backup?"),
                    Words::default(),
                    store.t("Compare", "Comparar"),
                    store.t("Compare with the chosen backup", "Comparar com o backup escolhido"),
                    Icon::Swap,
                ),
                Ask::Restore => (
                    words!("Restore which backup?", "Restaurar qual backup?"),
                    words!(
                        "Replaces the five profiles. The present state is saved first.",
                        "Substitui os cinco perfis. O estado atual é salvo antes."
                    ),
                    store.t("Restore", "Restaurar"),
                    store.t("Restore the chosen backup", "Restaurar o backup escolhido"),
                    Icon::Undo,
                ),
            };
            let list = choose(
                "Backup",
                move || {
                    listed
                        .iter()
                        .map(|(file, name)| SelectItem::new(file.clone(), name.clone()))
                        .collect()
                },
                move || Some(store.file.get().into()),
                move |file| store.file.set(file.to_owned()),
                || false,
                list_box(shown).w(px(290.0)),
            );
            Strip {
                tone: (ask == Ask::Restore).then_some("pending"),
                title,
                detail,
                ask: Some(list.into_element()),
                actions: vec![
                    close(store, store.t("Cancel", "Cancelar")),
                    action(label, move || store.answer(ask))
                        .primary()
                        .icon(glyph)
                        .name(said),
                ],
                ..Default::default()
            }
        }
    }
}

impl Strip {
    fn build(self, store: Store) -> impl IntoElement {
        let Self {
            tone,
            color,
            title: name,
            detail,
            steps,
            actions,
            ask,
        } = self;
        let (idle, name, detail) = (name.is_empty(), store.tr(&name), store.tr(&detail));
        row()
            .flex_shrink_0()
            .justify_between()
            .gap(px(20.0))
            .min_h(px(104.0))
            .px(px(24.0))
            .py(px(12.0))
            .when_some(tone, |v, tone| v.bg(move || paint(tone)))
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.0))
                    .gap(px(3.0))
                    .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
                    .child(if idle {
                        body(store.t("Nothing to write", "Nada a gravar"))
                            .text_color(|| paint("muted-foreground"))
                            .into_element()
                    } else {
                        row().children(color.map(swatch)).child(title(name)).into_element()
                    })
                    .children((!detail.is_empty()).then(|| {
                        quiet(detail).text_color(move || {
                            paint(if tone.is_some() {
                                "foreground"
                            } else {
                                "muted-foreground"
                            })
                        })
                    }))
                    .children(steps.map(|steps| {
                        view()
                            .flex_row()
                            .gap(px(18.0))
                            .pt(px(4.0))
                            .children(steps.into_iter().zip(STEPS).map(|(step, (en, pt))| {
                                let name = store.t(en, pt);
                                let (glyph, said, ink) = match step {
                                    Step::Done => (Icon::Check, store.t("done", "feito"), "primary"),
                                    Step::Now => (Icon::Ring, store.t("under way", "em andamento"), "primary"),
                                    Step::Failed => (Icon::Close, store.t("failed", "falhou"), "danger-line"),
                                    Step::Missing => (Icon::Ring, store.t("to do", "falta"), "foreground"),
                                };
                                row().gap(px(5.0)).child(icon(glyph, 16.0, move || paint(ink))).child(
                                    quiet(name)
                                        .text_color(|| paint("foreground"))
                                        .label(format!("{name}: {said}")),
                                )
                            }))
                    })),
            )
            .child(row().flex_shrink_0().children(ask).children(actions))
    }
}
