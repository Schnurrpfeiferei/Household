//! The core's mascot frames, for the shells to paint.

use app_core as core;

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum MascotMove {
    Hello,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum MascotSegment {
    Move {
        x: f32,
        y: f32,
    },
    Line {
        x: f32,
        y: f32,
    },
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

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum MascotPaint {
    /// `0xRRGGBB`.
    Rgb { value: u32 },
    /// The theme's `ink-soft`.
    InkSoft,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MascotShape {
    pub path: Vec<MascotSegment>,
    pub fill: Option<MascotPaint>,
    pub stroke: Option<MascotPaint>,
    pub width: f32,
    pub opacity: f32,
}

impl From<MascotMove> for core::MascotMove {
    fn from(value: MascotMove) -> Self {
        match value {
            MascotMove::Hello => Self::Hello,
            MascotMove::Done => Self::Done,
        }
    }
}

impl From<core::Paint> for MascotPaint {
    fn from(value: core::Paint) -> Self {
        match value {
            core::Paint::Rgb { value } => Self::Rgb { value },
            core::Paint::InkSoft => Self::InkSoft,
        }
    }
}

impl From<core::PathSegment> for MascotSegment {
    fn from(value: core::PathSegment) -> Self {
        use core::PathSegment as S;
        match value {
            S::Move { x, y } => Self::Move { x, y },
            S::Line { x, y } => Self::Line { x, y },
            S::Curve {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => Self::Curve {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            },
            S::Close => Self::Close,
        }
    }
}

/// Left, top, width and height of the area every frame fits in.
#[uniffi::export]
pub fn mascot_view_box() -> Vec<f32> {
    core::MASCOT_VIEW.to_vec()
}

/// How long a move takes. The frame at that time is the pose that is held, and
/// the only one to show with reduced motion.
#[uniffi::export]
pub fn mascot_duration_ms(mascot: MascotMove) -> u32 {
    core::MascotMove::from(mascot).duration_ms()
}

#[uniffi::export]
pub fn mascot_frame(mascot: MascotMove, at_ms: u32) -> Vec<MascotShape> {
    core::mascot_frame(mascot.into(), at_ms)
        .into_iter()
        .map(
            |core::MascotShape {
                 path,
                 fill,
                 stroke,
                 width,
                 opacity,
             }| MascotShape {
                path: path.into_iter().map(Into::into).collect(),
                fill: fill.map(Into::into),
                stroke: stroke.map(Into::into),
                width,
                opacity,
            },
        )
        .collect()
}
