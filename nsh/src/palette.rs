//! Every color of the app is a name in `theme.json`, light and dark.

use std::cell::RefCell;

use nsh_base::Theme;
use nsh_core::element::AdaptiveColor;
use nsh_core::prelude::*;

pub const BUILT_IN: &str = include_str!("../theme.json");

thread_local! {
    /// The tokens only reach `theme()` after the first render: until then the colors come from here.
    static LOADED: RefCell<Option<Theme>> = const { RefCell::new(None) };
}

pub fn apply() {
    let theme = Theme::from_json(BUILT_IN).expect("the palette is tested");
    LOADED.set(Some(theme.clone()));
    set_tokens(theme);
}

/// A color by its name in `theme.json`. A wrong name is loud, so that review sees it.
pub fn paint(name: &str) -> AdaptiveColor {
    let early = || LOADED.with_borrow(|theme| theme.as_ref()?.color(name));
    nsh_base::theme().color(name).or_else(early).unwrap_or_else(|| {
        log::error!("theme.json has no color named {name}");
        rgb(0xff00ff).into()
    })
}
