//! The bottom of the window: what will be written, what was proved, and what to do next.

use aymur_core::ops::Mode;
use aymur_core::panel::{kind_text, level_text, light_text, mode_name, when_text};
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

const STEPS: [&str; 4] = ["Salvo", "Gravado", "Conferido", "Mantido ao reconectar"];

#[derive(Default)]
struct Strip {
    /// The color under it, when it asks for care.
    tone: Option<&'static str>,
    color: Option<[u8; 3]>,
    title: String,
    detail: String,
    steps: Option<[Step; 4]>,
    actions: Vec<Action>,
    ask: Option<AnyElement>,
}

pub fn strip(store: Store) -> impl IntoElement {
    dynamic(move || {
        let (over, phase, proof) = (store.over.get(), store.phase.get(), store.proof.get());
        let _ = (store.level.get(), store.mouse.with(Option::is_some));
        untracked(|| match (over, phase) {
            (Some(over), _) => covering(store, over),
            (None, Phase::Pending(change)) => pending(store, change),
            (None, Phase::Writing(change)) => Strip {
                tone: Some("pending"),
                title: "Não desconecte o cabo".into(),
                detail: match change {
                    Change::Dpi(_) => format!("Gravando o nível {}.", store.level.get() + 1),
                    Change::Light(_) => "Gravando a luz.".into(),
                },
                steps: Some([Step::Now, Step::Now, Step::Now, Step::Missing]),
                ..Default::default()
            },
            (None, Phase::Broken { change, backup }) => broken(store, change, backup),
            (None, Phase::Blocked(problem)) => Strip {
                tone: Some("danger"),
                title: "Gravação bloqueada".into(),
                detail: format!("{problem}. Nada foi gravado."),
                actions: vec![again(store)],
                ..Default::default()
            },
            (None, Phase::Trouble { title, detail }) => Strip {
                tone: Some("danger"),
                title: title.into(),
                detail,
                actions: vec![again(store)],
                ..Default::default()
            },
            (None, _) => match proof {
                Some(proof) => Strip {
                    title: proof.title.into(),
                    detail: format!(
                        "{} Para provar que ficou no mouse, desconecte, reconecte e compare.",
                        proof.note
                    )
                    .trim()
                    .into(),
                    steps: Some([Step::Done, Step::Done, Step::Done, Step::Missing]),
                    actions: proof
                        .after
                        .map(|_| {
                            action("Já reconectei, comparar", move || store.prove())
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
        .build()
    })
}

fn again(store: Store) -> Action {
    action("Ler de novo", move || store.read()).primary().icon(Icon::Search)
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
        detail: "Cerca de 2 segundos. Não desconecte o cabo.".into(),
        steps: Some([Step::Missing; 4]),
        actions: vec![
            action("Desfazer", move || store.undo()).icon(Icon::Close),
            action("Gravar no mouse", move || store.write())
                .primary()
                .icon(Icon::Save),
        ],
        ..Default::default()
    };
    match change {
        Change::Dpi(dpi) => {
            strip.title = format!("Nível {}: de {} para {dpi}", level + 1, level_text(&now));
            if !now.on {
                strip.detail = format!("Nível desligado: sem efeito até ser ligado. {}", strip.detail);
            }
        }
        Change::Light(light) => {
            let stored = store.profile(active, |p| p.light).unwrap_or(light);
            let colored = light.mode.is_some_and(Mode::uses_color);
            strip.color = colored.then_some(light.color);
            strip.title = format!("Luz: {}", light_text(&light));
            if let (true, Some(brightness)) = (light.brightness != stored.brightness, light.brightness) {
                strip.title += &format!(", brilho {brightness}");
            }
            if colored && !stored.mode.is_some_and(Mode::uses_color) {
                strip.detail = format!("Substitui o modo {}. {}", mode_name(stored.mode), strip.detail);
            }
        }
    }
    strip
}

fn broken(store: Store, change: Option<Change>, backup: Option<String>) -> Strip {
    let what = match change {
        Some(Change::Dpi(_)) => format!("O nível {} pode estar errado.", store.level.get() + 1),
        Some(Change::Light(_)) => "A luz pode estar errada.".into(),
        None => "O mouse pode estar com dados errados.".into(),
    };
    Strip {
        tone: Some("danger"),
        title: "A gravação parou no meio".into(),
        detail: format!("{what} Não desconecte o cabo."),
        steps: backup
            .as_ref()
            .map(|_| [Step::Done, Step::Failed, Step::Missing, Step::Missing]),
        actions: vec![match backup {
            Some(file) => action("Restaurar estado salvo", move || {
                store.restore(file.clone(), "Estado salvo restaurado e conferido");
            })
            .primary()
            .icon(Icon::Undo),
            None => again(store),
        }],
        ..Default::default()
    }
}

fn covering(store: Store, over: Over) -> Strip {
    match over {
        Over::Busy { title, detail } => {
            let tone = title.starts_with("Não").then_some("pending");
            Strip {
                tone,
                title: title.into(),
                detail: detail.into(),
                ..Default::default()
            }
        }
        Over::Said { title, detail } => Strip {
            title,
            detail,
            actions: vec![close(store, "Fechar")],
            ..Default::default()
        },
        Over::Kept => Strip {
            title: "A mudança ficou no mouse".into(),
            steps: Some([Step::Done; 4]),
            actions: vec![close(store, "Fechar")],
            ..Default::default()
        },
        Over::Ask(ask, entries) => {
            let name = |file: &str| {
                let entry = entries.iter().find(|entry| entry.file == file);
                entry
                    .map(|e| format!("{}, {}", when_text(&e.when), kind_text(&e.kind)))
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
                    "Comparar com qual backup?",
                    "",
                    "Comparar",
                    "Comparar com o backup escolhido",
                    Icon::Swap,
                ),
                Ask::Restore => (
                    "Restaurar qual backup?",
                    "Substitui os cinco perfis. O estado atual é salvo antes.",
                    "Restaurar",
                    "Restaurar o backup escolhido",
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
                title: title.into(),
                detail: detail.into(),
                ask: Some(list.into_element()),
                actions: vec![
                    close(store, "Cancelar"),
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
    fn build(self) -> impl IntoElement {
        let Self {
            tone,
            color,
            title: name,
            detail,
            steps,
            actions,
            ask,
        } = self;
        let idle = name.is_empty();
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
                        body("Nada a gravar")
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
                            .children(steps.into_iter().zip(STEPS).map(|(step, name)| {
                                let (glyph, said, ink) = match step {
                                    Step::Done => (Icon::Check, "feito", "primary"),
                                    Step::Now => (Icon::Ring, "em andamento", "primary"),
                                    Step::Failed => (Icon::Close, "falhou", "danger-line"),
                                    Step::Missing => (Icon::Ring, "falta", "foreground"),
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
