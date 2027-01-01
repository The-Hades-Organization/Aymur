//! The five profiles side by side. Nothing here is changed.

use aymur_core::ops::Mode;
use aymur_core::panel::{hex, level_text, mode_name};
use aymur_core::state::Profile;
use nsh_core::prelude::*;

use super::light::swatch;
use crate::store::Store;
use crate::ui::{body, paint, quiet, row, strong};

const PARTS: [&str; 9] = [
    "Esquerdo",
    "Direito",
    "Rodinha",
    "Lateral da frente",
    "Lateral de trás",
    "Botão DPI",
    "Botão da luz",
    "Rodinha acima",
    "Rodinha abaixo",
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
            format!("DPI, nível {}", i + 1),
            each(&|p| {
                let level = &p.levels[i];
                match (level.on, p.level == Some(i as u8)) {
                    (true, true) => strong(format!("{} em uso", level_text(level)))
                        .number_of_lines(1)
                        .into_element(),
                    (true, false) => words(level_text(level)),
                    (false, _) => faint(format!("{} desligado", level_text(level))),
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
            "Só leitura",
            (0..all.len()).map(|i| {
                row()
                    .child(strong(format!("Perfil {}", i + 1)))
                    .children((i == active).then(|| quiet("ativo")))
                    .into_element()
            }),
        ))
        .children(levels.collect::<Vec<_>>())
        .child(line("Modo da luz", each(&|p| words(mode_name(p.light.mode).into()))))
        .child(line(
            "Cor",
            each(&|p| match p.light.mode.is_some_and(Mode::uses_color) {
                true => row()
                    .child(swatch(p.light.color))
                    .child(body(hex(p.light.color)))
                    .into_element(),
                false => faint(format!("{} sem uso", hex(p.light.color))),
            }),
        ))
        .child(line(
            "Brilho",
            each(&|p| words(p.light.brightness.map_or("?".into(), |b| b.to_string()))),
        ))
        .child(line("Velocidade", each(&|p| words(p.speed.to_string()))))
        .child(line(
            "Taxa de envio",
            each(&|p| words(p.rate.map_or("?".into(), |rate| format!("{rate} Hz")))),
        ))
        .children(
            differ
                .into_iter()
                .map(|i| line(PARTS[i], each(&|p| words(p.buttons[i].clone()))))
                .collect::<Vec<_>>(),
        )
        .child(view().pt(px(10.0)).child(quiet(format!(
                "Iguais em todos. {}.",
                same.iter()
                    .map(|i| format!("{}: {}", PARTS[*i], all[0].buttons[*i]))
                    .collect::<Vec<_>>()
                    .join("; ")
            ))))
}
