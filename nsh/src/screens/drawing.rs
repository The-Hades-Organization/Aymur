//! The mouse, the names of its parts, and the line from its DPI button to the value: the ruler itself.

use aymur_core::ops::Mode;
use aymur_core::panel::to_ruler;
use nsh_core::canvas::{CanvasTextAlign, CanvasTextBaseline, FillRule, LineCap, LineJoin, svg_path};
use nsh_core::prelude::*;

use crate::store::{Change, Phase, Store};
use crate::ui::paint;

pub const HEIGHT: f32 = 490.0;
/// Where the ruler is, from the top.
pub const RULER_Y: f32 = 300.0;
/// Where the column of the DPI starts.
pub const COLUMN: f32 = 404.0;
pub const RIGHT: f32 = 40.0;
/// The middle of the mouse.
pub const MOUSE_X: f32 = 213.0;
/// Under the mouse, where the light is named.
pub const LIGHT_Y: f32 = TOP + 272.0;
const LEFT: f32 = MOUSE_X - 71.0;
const TOP: f32 = RULER_Y - 120.0;
const RULER_X: f32 = COLUMN + 24.0;

/// Where `dpi` is on a ruler that goes from `start` to `end`.
fn along(dpi: u32, start: f32, end: f32) -> f32 {
    start + (to_ruler(dpi) as f32 - 1.0) / 44.0 * (end - start)
}

pub fn drawing(store: Store, number: usize) -> impl IntoElement {
    let width = signal(0.0_f32);
    canvas(move || draw(store, number, width.get()))
        .absolute()
        .top(px(0.0))
        .left(px(0.0))
        .right(px(0.0))
        .h(px(HEIGHT))
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .accessibility_elements_hidden(true)
}

fn draw(store: Store, number: usize, width: f32) -> Painter {
    let own = number == store.active();
    let end = width - RIGHT - 24.0;
    let mut p = Painter::new().line_cap(LineCap::Round).line_join(LineJoin::Round);
    if end < RULER_X + 100.0 {
        return p;
    }
    p = names(store, ruler(p, end));
    if own {
        p = link(p, store, end);
    }
    mouse(p, store, number, own)
}

fn ruler(mut p: Painter, end: f32) -> Painter {
    let x = |dpi| along(dpi, RULER_X, end);
    let tick = |p: Painter, dpi: u32, half: f32| p.move_to(x(dpi), RULER_Y - half).line_to(x(dpi), RULER_Y + half);
    p = p.stroke_color(color(paint("line"))).line_width(1.0).begin_path();
    p = p.move_to(x(100), RULER_Y).line_to(x(4300), RULER_Y);
    for dpi in (500..=4000).step_by(500) {
        p = tick(p, dpi, if dpi % 1000 == 0 { 7.0 } else { 4.0 });
    }
    p = [100, 4300, 7200]
        .into_iter()
        .fold(p, |p, dpi| tick(p, dpi, 7.0))
        .stroke();
    p = p
        .fill_color(color(paint("muted-foreground")))
        .font("400 13px Commissioner")
        .text_align(CanvasTextAlign::Center)
        .text_baseline(CanvasTextBaseline::Middle);
    for dpi in [100, 1000, 2000, 3000, 4000, 7200] {
        p = p.fill_text(&dpi.to_string(), x(dpi), RULER_Y + 27.0);
    }
    p
}

fn names(store: Store, mut p: Painter) -> Painter {
    // Name, where the line touches the mouse, height of the name.
    const WEST: [((&str, &str), f32, f32, f32); 3] = [
        (("Left", "Esquerdo"), 42.0, 66.0, 66.0),
        (("Side, front", "Lateral da frente"), 9.0, 105.0, 105.0),
        (("Side, rear", "Lateral de trás"), 9.0, 145.0, 145.0),
    ];
    const EAST: [((&str, &str), f32, f32, f32); 3] = [
        (("Right", "Direito"), 100.0, 60.0, 60.0),
        (("Wheel", "Rodinha"), 78.0, 84.0, 84.0),
        (("Light button", "Botão da luz"), 78.0, 147.0, 147.0),
    ];
    p = p
        .stroke_color(color(paint("line")))
        .line_width(1.0)
        .text_baseline(CanvasTextBaseline::Middle);
    for (side, names, edge) in [
        (CanvasTextAlign::Right, WEST, LEFT - 6.0),
        (CanvasTextAlign::Left, EAST, LEFT + 148.0),
    ] {
        let gap = if edge < LEFT { -5.0 } else { 5.0 };
        for ((en, pt), x, y, at) in names {
            p = p
                .begin_path()
                .move_to(edge, TOP + at)
                .line_to(LEFT + x, TOP + y)
                .stroke();
            p = p.text_align(side).fill_text(store.t(en, pt), edge + gap, TOP + at);
        }
    }
    p.begin_path()
        .move_to(MOUSE_X, TOP + 236.0)
        .line_to(MOUSE_X, LIGHT_Y)
        .stroke()
}

/// Whole when it is in the mouse, dashed when it is not yet, broken when it stopped midway.
fn link(p: Painter, store: Store, end: f32) -> Painter {
    let value = along(store.dpi(), RULER_X, end);
    let start = LEFT + 81.0;
    let of_dpi = !matches!(store.change(), Some(Change::Light(_)));
    let phase = store.phase.get();
    let line = |p: Painter, from: f32, to: f32| p.begin_path().move_to(from, RULER_Y).line_to(to, RULER_Y).stroke();
    let p = p
        .save()
        .stroke_color(color(paint("brand")))
        .line_width(4.0)
        .line_cap(LineCap::Butt);
    let p = match phase {
        Phase::Pending(_) | Phase::Writing(_) if of_dpi => line(p.line_dash(&[Points(9.0), Points(6.0)]), start, value),
        Phase::Broken { .. } if of_dpi => {
            let middle = (start + value) / 2.0;
            let p = line(p, start, middle - 12.0).stroke_color(color(paint("danger-line")));
            line(p, middle + 12.0, value)
        }
        _ => line(p, start, value),
    };
    p.restore()
        .fill_color(color(paint("foreground")))
        .font("700 13px Commissioner")
        .text_align(CanvasTextAlign::Left)
        .text_baseline(CanvasTextBaseline::Middle)
        .fill_text("DPI", LEFT + 153.0, RULER_Y - 13.0)
}

fn mouse(p: Painter, store: Store, number: usize, own: bool) -> Painter {
    let ink = color(paint("foreground"));
    let paper = color(paint("background"));
    let light = store.light_of(number);
    let shown = light.filter(|light| light.mode.is_some_and(Mode::uses_color));
    let spot = svg_path("M63 212h16a12 12 0 0 1 0 24H63a12 12 0 0 1 0-24Z");
    let button = svg_path("M66 110h10a5 5 0 0 1 5 5v10a5 5 0 0 1-5 5h-10a5 5 0 0 1-5-5v-10a5 5 0 0 1 5-5Z");
    let mut p = p.save().translate(LEFT, TOP).line_width(1.6).stroke_color(ink);
    for path in [
        // The cable, the body, the line between the buttons, the sides and the two small buttons.
        "M71 12V42M71 42C30 42 17 62 17 102C17 130 11 150 11 182C11 236 34 276 71 276C108 276 131 236 131 182C131 150 125 130 125 102C125 62 112 42 71 42",
        "M71 42V62M71 108V110M71 130V147M71 161V169M18 133C32 133 44 169 71 169C98 169 110 133 124 133",
        "M71 62a7 7 0 0 1 7 7v32a7 7 0 0 1-14 0V69a7 7 0 0 1 7-7Z",
        "M16 100C11 100 9 103 9 109V124C9 130 12 132 17 132",
        "M17 138C11 138 8 140 8 146C8 156 10 164 15 166",
        "M67 147h8a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3h-8a3 3 0 0 1-3-3v-8a3 3 0 0 1 3-3Z",
    ] {
        p = p.stroke_path(&svg_path(path));
    }
    if let Some(light) = shown {
        let [red, green, blue] = light.color.map(u32::from);
        p = p
            .fill_color(rgb(red << 16 | green << 8 | blue))
            .fill_path(&spot, FillRule::NonZero);
    }
    p = p.stroke_path(&spot);
    if light.is_some_and(|light| matches!(light.mode, Some(Mode::Wave | Mode::Rainbow))) {
        p = p.stroke_path(&svg_path("M58 224C62 216 66 216 71 224S80 232 84 224"));
    }
    p.fill_color(paper)
        .fill_path(&button, FillRule::NonZero)
        .line_width(if own { 2.6 } else { 1.6 })
        .stroke_color(if own { color(paint("brand")) } else { ink })
        .stroke_path(&button)
        .restore()
}
