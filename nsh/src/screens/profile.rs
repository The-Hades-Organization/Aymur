//! One profile: its levels, the DPI over the ruler, and the light.

use aymur_core::panel::{RULER, dpis, from_ruler, level_text, to_ruler};
use nsh_base::{SelectItem, SliderValue, button, slider};
use nsh_core::prelude::*;

use super::{drawing, light};
use crate::store::{Change, Phase, Store};
use crate::ui::{Icon, action, choose, paint, quiet, ring, row, strong, title};

pub fn profile(store: Store, number: usize) -> impl IntoElement {
    let own = computed(move || number == store.active());
    // The one being changed, or the one in use where nothing can be changed.
    let level = computed(move || match own.get() {
        true => store.level.get(),
        false => store.profile(number, |p| p.level).flatten().unwrap_or(0).into(),
    });
    let note = computed(move || match own.get() {
        false => SharedString::from(format!(
            "{} {}",
            store.t("Read only: the active profile is", "Só leitura: o perfil ativo é o"),
            store.active() + 1
        )),
        true if !store.level_of(number, level.get()).exact && store.change().is_none() => {
            store.t("estimated value", "valor estimado").into()
        }
        true => "".into(),
    });
    let column = move |top: f32| {
        view()
            .absolute()
            .top(px(top))
            .left(px(drawing::COLUMN))
            .right(px(drawing::RIGHT))
    };
    view()
        .relative()
        .h(px(drawing::HEIGHT))
        .flex_shrink_0()
        .child(drawing::drawing(store, number))
        .child(
            column(8.0).child(
                row()
                    .gap(px(14.0))
                    .px(px(12.0))
                    .child(title(format!(
                        "{} {}",
                        store.t("DPI of profile", "DPI do perfil"),
                        number + 1
                    )))
                    .child(quiet(move || note.get())),
            ),
        )
        .child(
            column(46.0).child(
                view()
                    .flex_row()
                    .role(AccessibilityRole::Radiogroup)
                    .label(store.t("Levels", "Níveis"))
                    .children((0..5).map(move |i| level_button(store, number, i, level))),
            ),
        )
        .child(column(160.0).child(value(store, number, own, level)))
        .child(when(
            move || own.get(),
            move || column(drawing::RULER_Y - 15.0).px(px(13.0)).child(ruler(store)),
        ))
        .child(
            view()
                .absolute()
                .top(px(drawing::LIGHT_Y))
                .left(px(drawing::MOUSE_X - 160.0))
                .w(px(320.0))
                .items_center()
                .child(light::light(store, number)),
        )
}

fn level_button(store: Store, number: usize, i: usize, level: Memo<usize>) -> impl IntoElement {
    let on = move || level.get() == i;
    let this = move || store.level_of(number, i);
    let state = move || match (this().on, store.profile(number, |p| p.level).flatten() == Some(i as u8)) {
        (false, _) => store.t("off", "desligado"),
        (true, true) => store.t("in use", "em uso"),
        (true, false) => store.t("on", "ligado"),
    };
    button()
        .role(AccessibilityRole::Radio)
        .selected(on)
        .disabled(move || !store.can_change_dpi() || store.change().is_some())
        .accessibility_label(format!("{} {}", store.t("Level", "Nível"), i + 1))
        .on_press(move || store.choose_level(i))
        .flex_1()
        .gap(px(1.0))
        .px(px(12.0))
        .py(px(8.0))
        .rounded(px(6.0))
        .cursor_pointer()
        .style_when(on, |s| s.bg(|| paint("accent")))
        .hover(|s| s.bg(|| paint("accent")))
        .focus_visible(ring)
        .child(quiet(format!("{} {}", store.t("Level", "Nível"), i + 1)))
        .child(
            strong(move || SharedString::from(level_text(&this()))).text_color(move || {
                paint(if this().on || on() {
                    "foreground"
                } else {
                    "muted-foreground"
                })
            }),
        )
        .child(quiet(state))
}

fn value(store: Store, number: usize, own: Memo<bool>, level: Memo<usize>) -> impl IntoElement {
    let lost =
        move || matches!(store.phase.get(), Phase::Broken { change, .. } if !matches!(change, Some(Change::Light(_))));
    let stored = move || store.level_of(number, level.get());
    let shown = move || -> SharedString {
        match store.change() {
            _ if own.get() && lost() => "?".into(),
            Some(Change::Dpi(dpi)) if own.get() => dpi.to_string().into(),
            _ => level_text(&stored()).into(),
        }
    };
    let off = move || !own.get() || !store.can_change_dpi();
    let number_text = move || {
        text(shown)
            .text_size(px(84.0))
            .line_height(px(92.0))
            .font_weight(FontWeight::EXTRA_BOLD)
            .tabular_nums()
            .text_center()
    };
    let items = move || {
        let now = stored();
        let mut all: Vec<(u32, String)> = dpis().map(|dpi| (dpi.into(), dpi.to_string())).collect();
        if !now.exact {
            all.push((now.dpi, level_text(&now)));
            all.sort();
        }
        all.into_iter()
            .map(|(dpi, name)| SelectItem::new(dpi.to_string(), name))
            .collect()
    };
    let choice = move || {
        choose(
            move || {
                SharedString::from(format!(
                    "{} {}",
                    store.t("DPI of level", "DPI do nível"),
                    level.get() + 1
                ))
            },
            items,
            move || Some(SharedString::from(store.dpi().to_string())),
            move |next| match next.parse::<u16>() {
                Ok(dpi) if dpis().any(|known| known == dpi) => store.change_dpi(dpi),
                _ => store.undo(),
            },
            off,
            view()
                .items_center()
                .rounded(px(8.0))
                .px(px(16.0))
                .cursor_pointer()
                .child(number_text()),
        )
    };
    row()
        .justify_between()
        .h(px(96.0))
        .child(when(
            move || own.get(),
            move || {
                action(store.t("Less", "Menos"), move || store.step_dpi(false))
                    .icon(Icon::Minus)
                    .name(store.t("Lower the DPI", "Diminuir o DPI"))
                    .disabled(move || off() || store.dpi() <= 100)
            },
        ))
        .child(
            view()
                .flex_1()
                .items_center()
                .child(when(move || own.get(), choice).otherwise(number_text)),
        )
        .child(when(
            move || own.get(),
            move || {
                action(store.t("More", "Mais"), move || store.step_dpi(true))
                    .icon(Icon::Plus)
                    .name(store.t("Raise the DPI", "Aumentar o DPI"))
                    .disabled(move || off() || store.dpi() >= 7200)
            },
        ))
}

/// Only the handle: the line and the marks are drawn under it.
fn ruler(store: Store) -> impl IntoElement {
    slider()
        .min(RULER.0)
        .max(RULER.1)
        .step(1.0)
        .value(move || SliderValue::from(to_ruler(store.dpi())))
        .on_change(move |next: &SliderValue| store.change_dpi(from_ruler(next.end(), store.dpi())))
        .disabled(move || !store.can_change_dpi())
        .accessibility_label(store.t("DPI ruler", "Régua do DPI"))
        .h(px(30.0))
        .track_style(|s| s.h(px(30.0)).bg(transparent_black()))
        .range_style(|s| s.bg(transparent_black()))
        .thumb_style(|s| s.w(px(18.0)).h(px(28.0)).rounded(px(5.0)).bg(|| paint("brand")))
}
