//! Knolle, the mascot: paints the core's frames. It is decoration, so it has
//! no role and screen readers skip it. Each move plays once and holds still;
//! with reduced motion set it holds still from the start.

use std::time::Instant;

use app_core::{MASCOT_VIEW, MascotMove, MascotShape, Paint, PathSegment, mascot_frame};
use gpui::{
    Bounds, LineCap, LineJoin, PathBuilder, PathStyle, Pixels, Point, StrokeOptions, Window,
    canvas, point, prelude::*, px, rgba,
};

/// The move being shown, and since when.
#[derive(Debug, Clone, Copy)]
pub struct Playing {
    mascot: MascotMove,
    since: Instant,
}

impl Playing {
    pub fn new(mascot: MascotMove) -> Self {
        Self {
            mascot,
            since: Instant::now(),
        }
    }

    /// The frame to draw now, asking for the next one while the move runs.
    pub fn element(self, ink_soft: u32, reduce_motion: bool, window: &Window) -> impl IntoElement {
        let duration = self.mascot.duration_ms();
        let elapsed = u32::try_from(self.since.elapsed().as_millis()).unwrap_or(duration);
        let at = if reduce_motion {
            self.mascot.still_ms()
        } else {
            elapsed.min(duration)
        };
        if at < duration {
            window.request_animation_frame();
        }
        let shapes = mascot_frame(self.mascot, at);
        canvas(
            |_, _, _| {},
            move |bounds, (), window, _| paint(&shapes, bounds, ink_soft, window),
        )
        .w_full()
        .h(px(240.))
    }
}

fn paint(shapes: &[MascotShape], bounds: Bounds<Pixels>, ink_soft: u32, window: &mut Window) {
    let [left, top, width, height] = MASCOT_VIEW;
    // The whole view, as large as it fits, in the middle.
    let scale = (f32::from(bounds.size.width) / width).min(f32::from(bounds.size.height) / height);
    let origin = bounds.center() - point(px(width * scale / 2.), px(height * scale / 2.));
    let place = |x: f32, y: f32| -> Point<Pixels> {
        origin + point(px((x - left) * scale), px((y - top) * scale))
    };
    for shape in shapes {
        let colour = |paint: Paint| {
            let rgb = match paint {
                Paint::Rgb { value } => value,
                Paint::InkSoft => ink_soft,
            };
            let alpha = (shape.opacity.clamp(0., 1.) * 255.) as u32;
            rgba((rgb << 8) | alpha)
        };
        let build = |mut builder: PathBuilder| {
            for segment in &shape.path {
                match *segment {
                    PathSegment::Move { x, y } => builder.move_to(place(x, y)),
                    PathSegment::Line { x, y } => builder.line_to(place(x, y)),
                    PathSegment::Curve {
                        x1,
                        y1,
                        x2,
                        y2,
                        x,
                        y,
                    } => builder.cubic_bezier_to(place(x, y), place(x1, y1), place(x2, y2)),
                    PathSegment::Close => builder.close(),
                }
            }
            builder.build()
        };
        if let Some(fill) = shape.fill
            && let Ok(path) = build(PathBuilder::fill())
        {
            window.paint_path(path, colour(fill));
        }
        if let Some(stroke) = shape.stroke {
            let round = PathStyle::Stroke(StrokeOptions {
                line_width: shape.width * scale,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..StrokeOptions::default()
            });
            if let Ok(path) = build(PathBuilder::default().with_style(round)) {
                window.paint_path(path, colour(stroke));
            }
        }
    }
}
