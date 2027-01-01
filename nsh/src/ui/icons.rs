//! Line icons on a grid of 24.

use nsh_core::canvas::{LineCap, LineJoin, svg_path};
use nsh_core::element::AdaptiveColor;
use nsh_core::prelude::*;

macro_rules! icons {
    ($($name:ident = $path:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Icon { $($name),* }
        impl Icon {
            fn path(self) -> &'static str { match self { $(Icon::$name => $path),* } }
        }
    };
}

icons! {
    Mouse = "M12 3a6 6 0 0 1 6 6v6a6 6 0 0 1-12 0V9a6 6 0 0 1 6-6ZM12 7v4",
    Columns = "M5 4v16M10 4v16M14 4v16M19 4v16",
    Box = "M4 4h16v5H4zM6 9v11h12V9M10 13h4",
    Lamp = "M9 18h6M10 21h4M8.5 15C6.500 13.500 6 11.500 6 10a6 6 0 0 1 12 0c0 1.500-.5 3.500-2.500 5Z",
    Plus = "M12 5v14M5 12h14",
    Minus = "M5 12h14",
    Close = "M6 6l12 12M18 6L6 18",
    Check = "M5 12l5 5 9-10",
    Ring = "M17 12a5 5 0 1 1-10 0a5 5 0 1 1 10 0",
    Save = "M12 4v11M7 11l5 5 5-5M4 20h16",
    Undo = "M9 7L4 12l5 5M4 12h11a5 5 0 0 1 0 10h-2",
    Swap = "M4 8h14l-3-3M20 16H6l3 3",
    Search = "M17 11a6 6 0 1 1-12 0a6 6 0 1 1 12 0M16 16l4 4",
    Key = "M12 15a4 4 0 1 1-8 0a4 4 0 1 1 8 0M11 12l8-8M16 7l3 3",
    Down = "M6 9l6 6 6-6",
}

/// Only a drawing: whoever uses it says in words what it means.
pub fn icon(icon: Icon, side: f32, ink: impl Fn() -> AdaptiveColor + 'static) -> CanvasView {
    let path = svg_path(icon.path());
    canvas(move || {
        Painter::new()
            .scale(side / 24.0, side / 24.0)
            .line_width(1.9)
            .line_cap(LineCap::Round)
            .line_join(LineJoin::Round)
            .stroke_color(color(ink()))
            .stroke_path(&path)
    })
    .size(px(side))
    .flex_shrink_0()
    .accessibility_elements_hidden(true)
}
