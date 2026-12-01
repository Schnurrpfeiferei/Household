//! Knolle, the mascot: the drawing and timing of its "hello" and "all done"
//! moves, from `docs/design/mascot-preview.html`. A shell asks for the frame
//! at a time and fills and strokes the paths it gets, so that every app shows
//! the same moves.
//!
//! Each move plays once, in less than five seconds, and then holds still. With
//! reduced motion set, a shell draws [`still_ms`](MascotMove::still_ms) only.
//! The mascot is decoration: screen readers skip it.

use serde::{Deserialize, Serialize};

/// The part of the drawing every frame fits in: left, top, width, height.
pub const MASCOT_VIEW: [f32; 4] = [-6.0, 0.0, 212.0, 186.0];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MascotMove {
    Hello,
    Done,
}

impl MascotMove {
    /// How long the move takes.
    pub fn duration_ms(self) -> u32 {
        match self {
            Self::Hello => 2200,
            Self::Done => 1600,
        }
    }

    /// The time of the pose that is held afterwards.
    pub fn still_ms(self) -> u32 {
        self.duration_ms()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PathSegment {
    Move {
        x: f32,
        y: f32,
    },
    Line {
        x: f32,
        y: f32,
    },
    /// A cubic Bézier curve with two control points.
    Curve {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        x: f32,
        y: f32,
    },
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Paint {
    /// A colour of the mascot's own, as `0xRRGGBB`, the same in both themes.
    Rgb { value: u32 },
    /// The theme's `ink-soft`.
    InkSoft,
}

/// One path, painted in the order of the list it is in.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MascotShape {
    pub path: Vec<PathSegment>,
    pub fill: Option<Paint>,
    pub stroke: Option<Paint>,
    /// Stroke width in drawing units. Ends and joins are round.
    pub width: f32,
    pub opacity: f32,
}

const SKIN: Paint = Paint::Rgb { value: 0x00dc_ae68 };
const SHADE: Paint = Paint::Rgb { value: 0x00b5_813f };
const FACE: Paint = Paint::Rgb { value: 0x001d_1b18 };
const BLUSH: Paint = Paint::Rgb { value: 0x00e4_735a };

const BODY: &str = "M106 49C137 50 160 75 161 108C163 145 137 170 102 169C67 171 39 151 39 121C39 102 49 94 52 80C60 59 80 48 106 49Z";
const DIMPLES: &str = "M128 72q7-5 13 2M144 144q7-2 9-9M52 142q2 7 9 9M72 76q4-5 10-4";
const EYES: [&str; 2] = ["M69 107q7-10 14 0", "M113 107q7-10 14 0"];
const MOUTH: &str = "M88 117q10 20 20 0Z";
const ARM_LEFT: &str = "M44 124Q16 118 18 96";
const ARM_RIGHT: &str = "M156 124Q184 118 182 96";

/// A position of one moving part: scaled and turned about its origin, then
/// shifted.
#[derive(Clone, Copy)]
struct Pose {
    x: f32,
    y: f32,
    degrees: f32,
    scale_x: f32,
    scale_y: f32,
}

const REST: Pose = Pose {
    x: 0.0,
    y: 0.0,
    degrees: 0.0,
    scale_x: 1.0,
    scale_y: 1.0,
};

const fn turned(degrees: f32) -> Pose {
    Pose { degrees, ..REST }
}

const fn scaled(scale_x: f32, scale_y: f32) -> Pose {
    Pose {
        scale_x,
        scale_y,
        ..REST
    }
}

const fn jumped(y: f32, scale_x: f32, scale_y: f32) -> Pose {
    Pose {
        y,
        ..scaled(scale_x, scale_y)
    }
}

/// Keyframes as (offset from 0 to 1, pose, opacity).
type Track = [(f32, Pose, f32)];

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// The pose and opacity of a track at `progress`.
fn sample(track: &Track, progress: f32) -> (Pose, f32) {
    let after = track.iter().position(|(offset, ..)| *offset >= progress);
    let to = match after {
        Some(index) => index,
        None => track.len().saturating_sub(1),
    };
    let Some(&(to_at, b, b_opacity)) = track.get(to) else {
        return (REST, 1.0);
    };
    let (from_at, a, a_opacity) = track[to.saturating_sub(1)];
    let span = to_at - from_at;
    let t = if span > 0.0 {
        ((progress - from_at) / span).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let pose = Pose {
        x: mix(a.x, b.x, t),
        y: mix(a.y, b.y, t),
        degrees: mix(a.degrees, b.degrees, t),
        scale_x: mix(a.scale_x, b.scale_x, t),
        scale_y: mix(a.scale_y, b.scale_y, t),
    };
    (pose, mix(a_opacity, b_opacity, t))
}

/// Keyframes evenly spread over the move.
fn even<const N: usize>(poses: [Pose; N]) -> [(f32, Pose, f32); N] {
    let mut index = 0;
    poses.map(|pose| {
        let offset = index as f32 / (N.max(2) - 1) as f32;
        index += 1;
        (offset, pose, 1.0)
    })
}

/// The CSS `ease-in-out` curve, `cubic-bezier(.42, 0, .58, 1)`.
fn ease_in_out(x: f32) -> f32 {
    let at = |p1: f32, p2: f32, t: f32| {
        let u = 1.0 - t;
        3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t
    };
    // The horizontal curve only rises, so halving finds its parameter.
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..24 {
        let middle = (low + high) / 2.0;
        if at(0.42, 0.58, middle) < x {
            low = middle;
        } else {
            high = middle;
        }
    }
    at(0.0, 1.0, (low + high) / 2.0)
}

/// Reads the path commands the drawing uses: `M`, `C`, `Q`, `q`, `h`, `v` and
/// `Z`.
fn parse(data: &str) -> Vec<PathSegment> {
    let mut path = Vec::new();
    let (mut x, mut y) = (0.0_f32, 0.0_f32);
    let mut rest = data;
    while let Some(command) = rest.chars().next() {
        rest = &rest[command.len_utf8()..];
        let end = rest
            .find(|c: char| c.is_ascii_alphabetic())
            .unwrap_or(rest.len());
        let (arguments, after) = rest.split_at(end);
        rest = after;
        // A minus sign also separates numbers.
        let numbers: Vec<f32> = arguments
            .replace('-', " -")
            .split_whitespace()
            .filter_map(|n| n.parse().ok())
            .collect();
        match (command, numbers.as_slice()) {
            ('M', &[to_x, to_y]) => {
                (x, y) = (to_x, to_y);
                path.push(PathSegment::Move { x, y });
            }
            ('C', all) => {
                for &[x1, y1, x2, y2, to_x, to_y] in all.as_chunks::<6>().0 {
                    (x, y) = (to_x, to_y);
                    path.push(PathSegment::Curve {
                        x1,
                        y1,
                        x2,
                        y2,
                        x,
                        y,
                    });
                }
            }
            ('Q' | 'q', &[cx, cy, to_x, to_y]) => {
                let (dx, dy) = if command == 'q' { (x, y) } else { (0.0, 0.0) };
                let (cx, cy, to_x, to_y) = (cx + dx, cy + dy, to_x + dx, to_y + dy);
                let two_thirds = |from: f32, control: f32| from + (control - from) * 2.0 / 3.0;
                path.push(PathSegment::Curve {
                    x1: two_thirds(x, cx),
                    y1: two_thirds(y, cy),
                    x2: two_thirds(to_x, cx),
                    y2: two_thirds(to_y, cy),
                    x: to_x,
                    y: to_y,
                });
                (x, y) = (to_x, to_y);
            }
            ('h', &[by]) => {
                x += by;
                path.push(PathSegment::Line { x, y });
            }
            ('v', &[by]) => {
                y += by;
                path.push(PathSegment::Line { x, y });
            }
            ('Z', _) => path.push(PathSegment::Close),
            _ => {}
        }
    }
    path
}

fn ellipse(x: f32, y: f32, rx: f32, ry: f32) -> Vec<PathSegment> {
    // How far a curve's controls reach to follow a quarter circle.
    const REACH: f32 = 0.552_284_8;
    let (kx, ky) = (rx * REACH, ry * REACH);
    let curve = |x1, y1, x2, y2, x, y| PathSegment::Curve {
        x1,
        y1,
        x2,
        y2,
        x,
        y,
    };
    vec![
        PathSegment::Move { x: x + rx, y },
        curve(x + rx, y + ky, x + kx, y + ry, x, y + ry),
        curve(x - kx, y + ry, x - rx, y + ky, x - rx, y),
        curve(x - rx, y - ky, x - kx, y - ry, x, y - ry),
        curve(x + kx, y - ry, x + rx, y - ky, x + rx, y),
        PathSegment::Close,
    ]
}

fn filled(path: Vec<PathSegment>, paint: Paint) -> MascotShape {
    MascotShape {
        path,
        fill: Some(paint),
        stroke: None,
        width: 0.0,
        opacity: 1.0,
    }
}

fn stroked(path: Vec<PathSegment>, paint: Paint, width: f32) -> MascotShape {
    MascotShape {
        path,
        fill: None,
        stroke: Some(paint),
        width,
        opacity: 1.0,
    }
}

/// Moves a shape into a pose about `origin`.
fn place(shape: &mut MascotShape, pose: Pose, origin: (f32, f32)) {
    let (sin, cos) = pose.degrees.to_radians().sin_cos();
    let point = |x: &mut f32, y: &mut f32| {
        let (dx, dy) = (
            (*x - origin.0) * pose.scale_x,
            (*y - origin.1) * pose.scale_y,
        );
        *x = origin.0 + dx * cos - dy * sin + pose.x;
        *y = origin.1 + dx * sin + dy * cos + pose.y;
    };
    for segment in &mut shape.path {
        match segment {
            PathSegment::Move { x, y } | PathSegment::Line { x, y } => point(x, y),
            PathSegment::Curve {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => {
                point(x1, y1);
                point(x2, y2);
                point(x, y);
            }
            PathSegment::Close => {}
        }
    }
    // Lines grow and shrink with what they are part of.
    shape.width *= (pose.scale_x.abs() * pose.scale_y.abs()).sqrt();
}

/// The shapes of a move, `at_ms` after it began. Later times give the pose that
/// is held.
pub fn mascot_frame(mascot: MascotMove, at_ms: u32) -> Vec<MascotShape> {
    let progress = (at_ms as f32 / mascot.duration_ms() as f32).min(1.0);
    let t = ease_in_out(progress);
    let pose = |track: &Track| sample(track, t).0;

    let (all, shadow, arm_left, arm_right) = match mascot {
        MascotMove::Hello => (
            pose(&even([
                REST,
                turned(-6.0),
                turned(-5.0),
                turned(-6.0),
                REST,
            ])),
            REST,
            None,
            pose(&even([50.0, -24.0, 16.0, -24.0, 16.0, 0.0].map(turned))),
        ),
        MascotMove::Done => (
            pose(&[
                (0.0, REST, 1.0),
                (0.14, scaled(1.12, 0.84), 1.0),
                (0.34, jumped(-28.0, 0.93, 1.08), 1.0),
                (0.52, jumped(-25.2, 1.0, 1.0), 1.0),
                (0.66, scaled(1.13, 0.83), 1.0),
                (0.8, jumped(-5.0, 0.97, 1.04), 1.0),
                (1.0, REST, 1.0),
            ]),
            pose(&even([1.0, 1.1, 0.6, 1.15, 1.0].map(|s| scaled(s, s)))),
            Some(pose(&even([0.0, -30.0, 40.0, -10.0, 0.0].map(turned)))),
            pose(&even([0.0, 30.0, -40.0, 10.0, 0.0].map(turned))),
        ),
    };

    let mut ground = MascotShape {
        opacity: 0.12,
        ..filled(ellipse(100.0, 176.0, 66.0, 6.0), FACE)
    };
    place(&mut ground, shadow, (100.0, 176.0));

    let mut body = vec![
        filled(ellipse(76.0, 170.0, 15.0, 8.0), SHADE),
        filled(ellipse(126.0, 170.0, 15.0, 8.0), SHADE),
        filled(parse(BODY), SKIN),
        stroked(parse(DIMPLES), SHADE, 3.5),
    ];
    for (x, y, radius) in [
        (135.0, 76.0, 2.0),
        (147.0, 138.0, 2.0),
        (58.0, 142.0, 2.0),
        (112.0, 155.0, 2.5),
        (84.0, 63.0, 1.8),
    ] {
        body.push(filled(ellipse(x, y, radius, radius), SHADE));
    }
    body.extend(EYES.map(|eye| stroked(parse(eye), FACE, 4.0)));
    for x in [62.0, 134.0] {
        body.push(MascotShape {
            opacity: 0.55,
            ..filled(ellipse(x, 119.0, 8.0, 4.5), BLUSH)
        });
    }
    body.push(MascotShape {
        stroke: Some(FACE),
        width: 4.0,
        ..filled(parse(MOUTH), FACE)
    });
    let arms = [
        arm_left.map(|pose| (ARM_LEFT, pose, (40.0, 122.0))),
        Some((ARM_RIGHT, arm_right, (160.0, 122.0))),
    ];
    for (data, pose, origin) in arms.into_iter().flatten() {
        let mut arm = stroked(parse(data), SHADE, 12.0);
        place(&mut arm, pose, origin);
        body.push(arm);
    }
    for shape in &mut body {
        place(shape, all, (100.0, 170.0));
    }

    let sparks: &[(f32, f32)] = match mascot {
        MascotMove::Hello => &[(34.0, 56.0)],
        MascotMove::Done => &[(22.0, 54.0), (178.0, 34.0), (186.0, 120.0)],
    };
    let mut shapes = vec![ground];
    shapes.extend(body);
    for (index, &(x, y)) in sparks.iter().enumerate() {
        let delay = index as f32 * 0.1;
        let size = |s: f32, degrees: f32| Pose {
            degrees,
            ..scaled(s, s)
        };
        let (pose, opacity) = sample(
            &[
                (0.0, size(0.2, 0.0), 0.0),
                (0.2 + delay, size(0.3, 0.0), 0.0),
                (0.45 + delay, size(1.2, 45.0), 1.0),
                (1.0, size(0.8, 90.0), 0.0),
            ],
            t,
        );
        if opacity <= 0.0 {
            continue;
        }
        let data = format!(
            "M{x} {}v7M{x} {}v7M{} {y}h7M{} {y}h7",
            y - 10.0,
            y + 3.0,
            x - 10.0,
            x + 3.0
        );
        let mut spark = MascotShape {
            opacity,
            ..stroked(parse(&data), Paint::InkSoft, 3.5)
        };
        place(&mut spark, pose, (x, y));
        shapes.push(spark);
    }
    shapes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(shapes: &[MascotShape]) -> impl Iterator<Item = (f32, f32)> + '_ {
        shapes
            .iter()
            .flat_map(|shape| &shape.path)
            .filter_map(|segment| match *segment {
                PathSegment::Move { x, y }
                | PathSegment::Line { x, y }
                | PathSegment::Curve { x, y, .. } => Some((x, y)),
                PathSegment::Close => None,
            })
    }

    #[test]
    fn every_move_stays_in_view_and_comes_to_rest() {
        let [left, top, width, height] = MASCOT_VIEW;
        for mascot in [MascotMove::Hello, MascotMove::Done] {
            assert!(mascot.duration_ms() < 5000);
            for at in (0..=mascot.duration_ms()).step_by(40) {
                for (x, y) in points(&mascot_frame(mascot, at)) {
                    assert!(
                        (left..=left + width).contains(&x) && (top..=top + height).contains(&y),
                        "{mascot:?} at {at} ms leaves the view at {x} {y}"
                    );
                }
            }
            let held = mascot_frame(mascot, mascot.still_ms());
            assert_ne!(held, mascot_frame(mascot, mascot.duration_ms() / 3));
            assert_eq!(held, mascot_frame(mascot, mascot.duration_ms() * 10));
        }
    }
}
