//! The light under the mouse, and the small box that changes it.

use aymur_core::ops::Mode;
use aymur_core::panel::{LightEdit, hex, light_text, mode_name, parse_color};
use nsh_base::{PopoverEvent, SelectItem, popover};
use nsh_core::prelude::*;

use crate::store::{Change, Phase, Store};
use crate::ui::{Icon, action, body, choose, field, list_box, option, paint, quiet, row};

const COLORS: [([u8; 3], &str, &str); 6] = [
    ([255, 102, 0], "Orange", "Laranja"),
    ([255, 0, 0], "Red", "Vermelho"),
    ([0, 255, 0], "Green", "Verde"),
    ([0, 0, 255], "Blue", "Azul"),
    ([255, 0, 255], "Magenta", "Magenta"),
    ([255, 255, 255], "White", "Branco"),
];

pub fn swatch([red, green, blue]: [u8; 3]) -> View {
    let paint_of = u32::from(red) << 16 | u32::from(green) << 8 | u32::from(blue);
    view()
        .size(px(20.0))
        .flex_shrink_0()
        .rounded(px(4.0))
        .border(px(1.0))
        .border_color(|| paint("foreground"))
        .bg(rgb(paint_of))
}

pub fn light(store: Store, number: usize) -> impl IntoElement {
    let open = signal(false);
    let off = computed(move || number != store.active() || !store.can_change_light());
    let words = move || {
        let lost = matches!(
            store.phase.get(),
            Phase::Broken {
                change: Some(Change::Light(_)),
                ..
            }
        );
        match store.light_of(number) {
            Some(light) if !(lost && number == store.active()) => SharedString::from(format!(
                "{}: {}",
                store.t("Light", "Luz"),
                store.tr(&light_text(&light))
            )),
            _ => store.t("Light: ?", "Luz: ?").into(),
        }
    };
    popover()
        .open(move || Some(open.get()))
        .on_open_change(move |event: &PopoverEvent| {
            if let PopoverEvent::OpenChange(next, _) = event {
                open.set(*next && !off.get_untracked());
            }
        })
        .placement(Placement::Top)
        .offset(px(6.0))
        .popup_style(|s| {
            s.p(px(14.0))
                .rounded(px(8.0))
                .border(px(1.0))
                .border_color(|| paint("border"))
                .bg(|| paint("popover"))
                .font_family("Commissioner")
        })
        .trigger(
            action(words, || {})
                .icon(Icon::Lamp)
                .name(move || {
                    if off.get() {
                        words()
                    } else {
                        store.t("Change the light", "Mudar a luz").into()
                    }
                })
                .disabled(move || off.get()),
        )
        .child(choices(store, number))
}

/// What tells a mode apart in the list, in any language.
fn key(mode: Mode) -> String {
    format!("{mode:?}")
}

fn choices(store: Store, number: usize) -> impl IntoElement {
    let now = move || store.light_of(number);
    let mode = move || now().and_then(|light| light.mode);
    let typed = signal(None::<String>);
    let bad = move || typed.with(|typed| typed.as_deref().is_some_and(|text| parse_color(text).is_none()));
    let line =
        |name: &'static str, inside: AnyElement| row().min_h(px(38.0)).child(body(name).w(px(80.0))).child(inside);
    view()
        .gap(px(8.0))
        .w(px(344.0))
        .child(line(
            store.t("Mode", "Modo"),
            view()
                .flex_1()
                .child(choose(
                    store.t("Light mode", "Modo da luz"),
                    move || {
                        Mode::ALL
                            .iter()
                            .map(|m| SelectItem::new(key(*m), store.tr(&mode_name(Some(*m)))))
                            .collect()
                    },
                    move || mode().map(|mode| key(mode).into()),
                    move |next| {
                        if let Some(mode) = Mode::ALL.into_iter().find(|m| key(*m) == next) {
                            store.change_light(LightEdit::Mode(mode));
                        }
                    },
                    || false,
                    list_box(move || store.tr(&mode_name(mode())).into()),
                ))
                .into_element(),
        ))
        .child(line(
            store.t("Color", "Cor"),
            view()
                .flex_row()
                .role(AccessibilityRole::Radiogroup)
                .label(store.t("Color", "Cor"))
                .children(COLORS.into_iter().map(move |(color, en, pt)| {
                    let on = move || now().is_some_and(|l| l.color == color && l.mode.is_some_and(Mode::uses_color));
                    option(
                        store.t(en, pt),
                        on,
                        move || {
                            typed.set(None);
                            store.change_light(LightEdit::Color(color));
                        },
                        swatch(color),
                    )
                }))
                .into_element(),
        ))
        .child(line(
            store.t("Code", "Código"),
            row()
                .child(
                    field(
                        store.t("Color code", "Código da cor"),
                        move || {
                            typed
                                .get()
                                .unwrap_or_else(|| now().map(|light| hex(light.color)).unwrap_or_default())
                        },
                        bad,
                        move |text| {
                            typed.set(Some(text.to_owned()));
                            if let Some(color) = parse_color(text) {
                                store.change_light(LightEdit::Color(color));
                            }
                        },
                    )
                    .on_blur(move || typed.set(None))
                    .w(px(98.0)),
                )
                .child(when(bad, move || {
                    quiet(store.t("6 digits, like ff6600", "6 dígitos, como ff6600"))
                }))
                .into_element(),
        ))
        .child(line(
            store.t("Brightness", "Brilho"),
            view()
                .flex_row()
                .role(AccessibilityRole::Radiogroup)
                .label(store.t("Brightness", "Brilho"))
                .children((1..=3_u8).map(move |brightness| {
                    option(
                        format!("{} {brightness}", store.t("Brightness", "Brilho")),
                        move || now().is_some_and(|light| light.brightness == Some(brightness)),
                        move || store.change_light(LightEdit::Brightness(brightness)),
                        body(brightness.to_string()).font_weight(FontWeight::SEMIBOLD),
                    )
                }))
                .into_element(),
        ))
}
