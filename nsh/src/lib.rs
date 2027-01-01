//! Aymur drawn by Native Shell. Every rule comes from `aymur-core`.

pub mod palette;
mod screens;
mod store;
mod ui;

pub use store::{ask, give};

use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;

#[native_module("aymur/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    palette::apply();
    let store = store::Store::open();
    provide_context(store);
    let ready = fonts();
    app_window()
        .id("main")
        .title("Aymur")
        .default_size(size(px(1100.0), px(720.0)))
        .content(move || {
            provide_context(store);
            view()
                .flex_1()
                .bg(|| palette::paint("background"))
                .child(when(move || ready.get(), screens::shell))
        })
}

/// The fonts are in the program, so that it is one file. The canvas needs them from the first frame.
fn fonts() -> Signal<bool> {
    const FILES: [&[u8]; 4] = [
        include_bytes!("../assets/fonts/Commissioner-Regular.ttf"),
        include_bytes!("../assets/fonts/Commissioner-SemiBold.ttf"),
        include_bytes!("../assets/fonts/Commissioner-Bold.ttf"),
        include_bytes!("../assets/fonts/Commissioner-ExtraBold.ttf"),
    ];
    let ready = signal(false);
    spawn(async move {
        for answer in FILES.map(register_font) {
            if let Err(error) = answer.await {
                log::error!("a font was not registered: {error}");
            }
        }
        ready.set(true);
    });
    ready
}
