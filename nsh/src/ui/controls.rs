//! Buttons, fields and choices, each on the behavior of `nsh_base`.

use nsh_base::{Input, SelectEntry, SelectItem, button, input, select};
use nsh_core::element::StyleRefinement;
use nsh_core::prelude::*;

use super::{Icon, icon, paint};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// What to do next: one at a time.
    Primary,
    Quiet,
}

pub struct Action {
    label: Reactive<SharedString>,
    kind: Kind,
    icon: Option<Icon>,
    disabled: Reactive<bool>,
    name: Option<Reactive<SharedString>>,
    press: Box<dyn Fn()>,
}

pub fn action(label: impl IntoReactive<SharedString>, press: impl Fn() + 'static) -> Action {
    Action {
        label: label.into_reactive(),
        kind: Kind::Quiet,
        icon: None,
        disabled: false.into_reactive(),
        name: None,
        press: Box::new(press),
    }
}

impl Action {
    pub fn primary(mut self) -> Self {
        self.kind = Kind::Primary;
        self
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn disabled(mut self, disabled: impl IntoReactive<bool>) -> Self {
        self.disabled = disabled.into_reactive();
        self
    }
    /// What a screen reader says, when the label alone is not enough.
    pub fn name(mut self, name: impl IntoReactive<SharedString>) -> Self {
        self.name = Some(name.into_reactive());
        self
    }

    pub fn build(self) -> impl IntoElement + Styled {
        let Self {
            label,
            kind,
            icon: glyph,
            disabled,
            name,
            press,
        } = self;
        let off = computed(move || disabled.get());
        let ink = move || {
            paint(match (off.get(), kind) {
                (true, _) => "muted-foreground",
                (false, Kind::Primary) => "primary-foreground",
                (false, Kind::Quiet) => "primary",
            })
        };
        let mut b = button().disabled(off).on_press(press);
        if let Some(name) = name {
            b = b.accessibility_label(move || Some(name.get()));
        }
        b.flex_row()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .gap(px(7.0))
            .min_h(px(if kind == Kind::Primary { 40.0 } else { 36.0 }))
            .px(px(if kind == Kind::Primary { 16.0 } else { 12.0 }))
            .rounded(px(6.0))
            .cursor_pointer()
            .map(|b| match kind {
                Kind::Primary => b.bg(|| paint("primary")).hover(|s| s.opacity(0.9)),
                Kind::Quiet => b.hover(|s| s.bg(|| paint("accent"))),
            })
            .active(|s| s.opacity(0.75))
            .disabled_style(|s| s.bg(transparent_black()).opacity(1.0))
            .focus_visible(ring)
            .children(glyph.map(|g| icon(g, 18.0, ink)))
            .child(
                text(move || label.get())
                    .text_size(px(15.0))
                    .line_height(px(20.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .number_of_lines(1)
                    .text_color(ink),
            )
    }
}

impl IntoElement for Action {
    fn into_element(self) -> AnyElement {
        self.build().into_element()
    }
}

/// The focus ring, the same everywhere.
pub fn ring(s: StyleRefinement) -> StyleRefinement {
    s.outline(px(3.0))
        .outline_color(|| paint("ring"))
        .outline_offset(px(2.0))
}

/// A choice among others, marked by a frame: what is inside may be a color.
pub fn option(
    name: impl IntoReactive<SharedString>,
    on: impl Fn() -> bool + Copy + 'static,
    press: impl Fn() + 'static,
    inside: impl IntoElement,
) -> impl IntoElement + Styled {
    let name = name.into_reactive();
    button()
        .role(AccessibilityRole::Radio)
        .selected(on)
        .on_press(press)
        .accessibility_label(move || Some(name.get()))
        .size(px(36.0))
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .rounded(px(7.0))
        .border(px(2.0))
        .border_color(move || if on() { paint("foreground") } else { paint("popover") })
        .cursor_pointer()
        .hover(|s| s.bg(|| paint("accent")))
        .focus_visible(ring)
        .child(inside)
}

/// A line of text. Its owner writes the value back.
pub fn field(
    name: &'static str,
    value: impl Fn() -> String + 'static,
    bad: impl Fn() -> bool + Copy + 'static,
    change: impl Fn(&str) + 'static,
) -> Input {
    input()
        .label(name)
        .value(value)
        .on_change(move |t: &str| change(t))
        .min_h(px(36.0))
        .px(px(10.0))
        .text_size(px(15.0))
        .rounded(px(6.0))
        .border(px(1.0))
        .text_color(|| paint("foreground"))
        .caret_color(|| color(paint("foreground")))
        .bg(move || if bad() { paint("danger") } else { paint("card") })
        .border_color(move || if bad() { paint("danger-line") } else { paint("input") })
        .focus(|s| s.border_color(|| paint("ring")))
}

/// One of many, in a list that opens from `trigger`.
pub fn choose(
    name: impl IntoReactive<SharedString>,
    items: impl Fn() -> Vec<SelectItem> + 'static,
    value: impl Fn() -> Option<SharedString> + Copy + 'static,
    change: impl Fn(&str) + 'static,
    disabled: impl Fn() -> bool + Copy + 'static,
    trigger: impl IntoElement,
) -> impl IntoElement {
    let name = name.into_reactive();
    select()
        .items(items)
        .value(value)
        .disabled(disabled)
        .on_change(move |next: &Option<SharedString>| {
            if let Some(next) = next {
                change(next);
            }
        })
        .accessibility_label(move || Some(name.get()))
        .offset(px(4.0))
        .popup_style(|s| {
            s.p(px(4.0))
                .rounded(px(8.0))
                .border(px(1.0))
                .border_color(|| paint("input"))
                .bg(|| paint("popover"))
                .max_h(px(320.0))
                .min_w(px(130.0))
        })
        .item_class("rounded-md focus:bg-accent selected:font-bold")
        .render_item(|item: &SelectEntry| {
            view().px(px(10.0)).py(px(6.0)).child(
                text(item.title.clone())
                    .text_size(px(15.0))
                    .text_color(|| paint("popover-foreground")),
            )
        })
        .trigger(trigger)
}

/// The look of a closed list.
pub fn list_box(shown: impl Fn() -> SharedString + 'static) -> View {
    view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        .min_h(px(36.0))
        .pl(px(10.0))
        .pr(px(8.0))
        .rounded(px(6.0))
        .border(px(1.0))
        .border_color(|| paint("input"))
        .bg(|| paint("card"))
        .cursor_pointer()
        .child(
            text(shown)
                .text_size(px(15.0))
                .number_of_lines(1)
                .text_color(|| paint("foreground")),
        )
        .child(icon(Icon::Down, 16.0, || paint("muted-foreground")))
}
