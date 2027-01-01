//! The window: the tabs, the profile or the comparison, and the strip that writes.

mod compare;
mod drawing;
mod light;
mod profile;
mod strip;

use aymur_core::{
    lang::{Lang, Words},
    words,
};
use nsh_base::{PopoverEvent, SelectItem, button, popover};
use nsh_core::prelude::*;

use crate::store::{Ask, COMPARE, Phase, Store, store};
use crate::ui::{Icon, action, body, choose, icon, list_box, paint, quiet, ring, row, title};

pub fn shell() -> impl IntoElement {
    let store = store();
    // Alt and a number, in the order of the tabs.
    for tab in 0..=COMPARE {
        on_key(&format!("alt+{}", tab + 1), move |_| store.go(tab));
    }
    let message = computed(move || match store.phase.get() {
        Phase::Reading => Some((words!("Reading the mouse", "Lendo o mouse"), Words::default(), None)),
        Phase::NoMouse => Some((
            words!("Mouse not found", "Mouse não encontrado"),
            words!(
                "Check the cable or try another USB port.",
                "Confira o cabo ou tente outra porta USB."
            ),
            Some((words!("Search again", "Procurar de novo"), Icon::Search)),
        )),
        Phase::NoAccess => Some((
            words!("No permission to read the mouse", "Sem permissão para ler o mouse"),
            words!(
                "Run scripts/install-access.sh with sudo and plug the mouse in again.",
                "Rode scripts/install-access.sh com sudo e reconecte o mouse."
            ),
            Some((words!("Try again", "Tentar de novo"), Icon::Key)),
        )),
        Phase::Trouble { title, detail } if store.mouse.with(Option::is_none) => {
            Some((title, detail, Some((words!("Read again", "Ler de novo"), Icon::Search))))
        }
        Phase::Blocked(problem) if store.mouse.with(Option::is_none) => Some((
            words!("The mouse could not be read", "Não foi possível ler o mouse"),
            problem,
            Some((words!("Read again", "Ler de novo"), Icon::Search)),
        )),
        _ => None,
    });
    let covered = computed(move || message.with(Option::is_some));
    view()
        .flex_1()
        .min_h(px(0.0))
        .bg(|| paint("background"))
        .text_color(|| paint("foreground"))
        .font_family("Commissioner")
        .child(header(store, covered))
        .child(
            when(
                move || covered.get(),
                move || {
                    dynamic(move || {
                        let (name, detail, way_out) = message.get().unwrap_or_default();
                        view()
                            .flex_1()
                            .items_center()
                            .justify_center()
                            .gap(px(10.0))
                            .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
                            .child(title(store.tr(&name)))
                            .child(body(store.tr(&detail)).text_center())
                            .children(way_out.map(|(label, glyph)| {
                                action(store.tr(&label), move || store.read()).primary().icon(glyph)
                            }))
                    })
                },
            )
            .otherwise(move || {
                view()
                    .flex_1()
                    .min_h(px(0.0))
                    .child(scroll().flex_1().child(dynamic(move || {
                        // Another language draws the screen again.
                        let (tab, _) = (store.tab.get(), store.lang.get());
                        untracked(|| match tab {
                            COMPARE => compare::compare(store).into_element(),
                            number => profile::profile(store, number).into_element(),
                        })
                    })))
                    .child(strip::strip(store))
            }),
        )
}

fn header(store: Store, covered: Memo<bool>) -> impl IntoElement {
    let tab = move |number: usize| {
        let on = computed(move || !covered.get() && store.tab.get() == number);
        let (name, said) = if number == COMPARE {
            let said = store.t("Compare profiles", "Comparar perfis");
            (store.t("Compare", "Comparar").to_owned(), said.to_owned())
        } else {
            let name = format!("{} {}", store.t("Profile", "Perfil"), number + 1);
            (name.clone(), name)
        };
        let said = SharedString::from(said);
        button()
            .role(AccessibilityRole::Tab)
            .selected(on)
            .disabled(move || covered.get() || store.working())
            .accessibility_label(move || Some(said.clone()))
            .on_press(move || store.go(number))
            .flex_row()
            .items_center()
            .gap(px(7.0))
            .h(px(36.0))
            .px(px(9.0))
            .rounded(px(6.0))
            .cursor_pointer()
            .hover(|s| s.bg(|| paint("accent")))
            .style_when(on, |s| s.bg(|| paint("accent")))
            .focus_visible(ring)
            .child(icon(
                if number == COMPARE { Icon::Columns } else { Icon::Mouse },
                18.0,
                || paint("foreground"),
            ))
            .child(body(name).number_of_lines(1).font_weight(FontWeight::SEMIBOLD))
            .child(when(
                move || !covered.get() && number == store.active(),
                move || quiet(store.t("active", "ativo")),
            ))
    };
    row()
        .justify_between()
        .flex_shrink_0()
        .px(px(24.0))
        .py(px(12.0))
        .child(dynamic(move || {
            store.lang.get();
            untracked(|| {
                view()
                    .flex_row()
                    .gap(px(4.0))
                    .role(AccessibilityRole::Tablist)
                    .label(store.t("Profiles", "Perfis"))
                    .children((0..=COMPARE).map(tab))
            })
        }))
        .child(
            row()
                // Out of what is drawn again, so that the focus stays on it.
                .child(languages(store))
                .child(dynamic(move || {
                    store.lang.get();
                    untracked(|| backup_menu(store, covered))
                })),
        )
}

fn languages(store: Store) -> impl IntoElement {
    choose(
        move || store.t("Language", "Idioma"),
        || {
            Lang::ALL
                .iter()
                .map(|lang| SelectItem::new(lang.code(), lang.name()))
                .collect()
        },
        move || Some(store.lang.get().code().into()),
        move |code| {
            if let Some(lang) = Lang::from_code(code) {
                store.speak(lang);
            }
        },
        || false,
        list_box(move || store.t("EN", "PT").into()),
    )
}

fn backup_menu(store: Store, covered: Memo<bool>) -> impl IntoElement {
    let open = signal(false);
    let off = computed(move || covered.get() || !store.can_use_backups());
    let item = move |label: &'static str, glyph: Icon, press: fn(Store)| {
        action(label, move || {
            open.set(false);
            press(store);
        })
        .icon(glyph)
        .build()
        .justify_start()
    };
    popover()
        .open(move || Some(open.get()))
        .on_open_change(move |event: &PopoverEvent| {
            if let PopoverEvent::OpenChange(next, _) = event {
                open.set(*next && !off.get_untracked());
            }
        })
        .align(Align::End)
        .offset(px(4.0))
        .popup_style(|s| {
            s.p(px(6.0))
                .rounded(px(8.0))
                .border(px(1.0))
                .border_color(|| paint("border"))
                .bg(|| paint("popover"))
                .font_family("Commissioner")
        })
        .trigger(
            action("Backup", || {})
                .icon(Icon::Box)
                .name("Backup")
                .disabled(move || off.get()),
        )
        .child(
            view()
                .child(item(
                    store.t("Save a backup", "Salvar backup"),
                    Icon::Save,
                    Store::back_up,
                ))
                .child(item(
                    store.t("Compare with a backup", "Comparar com backup"),
                    Icon::Swap,
                    |store| store.ask_backup(Ask::Compare),
                ))
                .child(item(
                    store.t("Restore a backup", "Restaurar backup"),
                    Icon::Undo,
                    |store| store.ask_backup(Ask::Restore),
                )),
        )
}
