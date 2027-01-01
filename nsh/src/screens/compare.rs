//! The five profiles side by side. Nothing here is changed.

use aymur_core::ops::Mode;
use aymur_core::panel::{hex, level_text, mode_name};
use aymur_core::state::Profile;
use nsh_core::prelude::*;

use super::light::swatch;
use crate::store::Store;
use crate::ui::{body, paint, quiet, row, strong};

const PARTS: [(&str, &str); 9] = [
    ("Left", "Esquerdo"),
    ("Right", "Direito"),
    ("Wheel", "Rodinha"),
    ("Side, front", "Lateral da frente"),
    ("Side, rear", "Lateral de trás"),
    ("DPI button", "Botão DPI"),
    ("Light button", "Botão da luz"),
    ("Wheel up", "Rodinha acima"),
    ("Wheel down", "Rodinha abaixo"),
];

fn line(name: impl IntoReactive<SharedString>, cells: impl IntoIterator<Item = AnyElement>) -> View {
    view()
        .flex_row()
        .items_center()
        .min_h(px(30.0))
        .border_b_1()
        .border_b_color(|| paint("border"))
        .child(quiet(name).w(px(150.0)).flex_shrink_0())
        .children(
            cells
                .into_iter()
                .map(|cell| view().flex_1().min_w(px(0.0)).pr(px(8.0)).child(cell)),
        )
}

pub fn compare(store: Store) -> impl IntoElement {
    let part = move |i: usize| store.t(PARTS[i].0, PARTS[i].1);
    let active = store.active();
    let all: Vec<Profile> = store
        .mouse
        .with(|mouse| mouse.as_ref().map(|m| m.profiles.clone()))
        .unwrap_or_default();
    let each = |see: &dyn Fn(&Profile) -> AnyElement| all.iter().map(see).collect::<Vec<_>>();
    let words = |text: String| body(text).number_of_lines(1).into_element();
    let faint = |text: String| quiet(text).number_of_lines(1).into_element();
    let levels = (0..5).map(|i| {
        line(
            format!("{} {}", store.t("DPI, level", "DPI, nível"), i + 1),
            each(&|p| {
                let level = &p.levels[i];
                match (level.on, p.level == Some(i as u8)) {
                    (true, true) => strong(format!("{} {}", level_text(level), store.t("in use", "em uso")))
                        .number_of_lines(1)
                        .into_element(),
                    (true, false) => words(level_text(level)),
                    (false, _) => faint(format!("{} {}", level_text(level), store.t("off", "desligado"))),
                }
            }),
        )
    });
    let (same, differ): (Vec<usize>, Vec<usize>) =
        (0..PARTS.len()).partition(|i| all.iter().all(|p| p.buttons[*i] == all[0].buttons[*i]));
    view()
        .px(px(24.0))
        .pb(px(12.0))
        .flex_shrink_0()
        .child(line(
            store.t("Read only", "Só leitura"),
            (0..all.len()).map(|i| {
                row()
                    .child(strong(format!("{} {}", store.t("Profile", "Perfil"), i + 1)))
                    .children((i == active).then(|| quiet(store.t("active", "ativo"))))
                    .into_element()
            }),
        ))
        .children(levels.collect::<Vec<_>>())
        .child(line(
            store.t("Light mode", "Modo da luz"),
            each(&|p| words(store.tr(&mode_name(p.light.mode)))),
        ))
        .child(line(
            store.t("Color", "Cor"),
            each(&|p| match p.light.mode.is_some_and(Mode::uses_color) {
                true => row()
                    .child(swatch(p.light.color))
                    .child(body(hex(p.light.color)))
                    .into_element(),
                false => faint(format!("{} {}", hex(p.light.color), store.t("unused", "sem uso"))),
            }),
        ))
        .child(line(
            store.t("Brightness", "Brilho"),
            each(&|p| words(p.light.brightness.map_or("?".into(), |b| b.to_string()))),
        ))
        .child(line(
            store.t("Speed", "Velocidade"),
            each(&|p| words(p.speed.to_string())),
        ))
        .child(line(
            store.t("Polling rate", "Taxa de envio"),
            each(&|p| words(p.rate.map_or("?".into(), |rate| format!("{rate} Hz")))),
        ))
        .children(
            differ
                .into_iter()
                .map(|i| line(part(i), each(&|p| words(store.tr(&p.buttons[i])))))
                .collect::<Vec<_>>(),
        )
        .child(view().pt(px(10.0)).child(quiet(format!(
                "{} {}.",
                store.t("The same in all.", "Iguais em todos."),
                same.iter()
                    .map(|i| format!("{}: {}", part(*i), store.tr(&all[0].buttons[*i])))
                    .collect::<Vec<_>>()
                    .join("; ")
            ))))
}
