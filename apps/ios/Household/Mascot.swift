import SwiftUI

/// Knolle, the mascot: paints the core's frames. A move plays once and holds
/// still; with Reduce Motion set it holds still from the start. It is
/// decoration, so VoiceOver skips it.
struct Mascot: View {
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    let move: MascotMove
    @State private var start = Date()
    @State private var finished = false

    var body: some View {
        let duration = mascotDurationMs(mascot: move)
        TimelineView(.animation(paused: finished || reduceMotion)) { timeline in
            let elapsed = max(0, timeline.date.timeIntervalSince(start) * 1000)
            let at = reduceMotion || finished ? duration : UInt32(min(elapsed, Double(duration)))
            Canvas { context, size in
                paint(mascotFrame(mascot: move, atMs: at), in: &context, size: size)
            }
        }
        .frame(height: 240)
        .accessibilityHidden(true)
        .task {
            start = Date()
            finished = false
            try? await Task.sleep(nanoseconds: UInt64(duration) * 1_000_000)
            finished = true
        }
    }

    private func paint(_ shapes: [MascotShape], in context: inout GraphicsContext, size: CGSize) {
        let box = mascotViewBox().map { CGFloat($0) }
        // The whole view, as large as it fits, in the middle.
        let scale = min(size.width / box[2], size.height / box[3])
        let origin = CGPoint(
            x: (size.width - box[2] * scale) / 2,
            y: (size.height - box[3] * scale) / 2
        )
        func point(_ x: Float, _ y: Float) -> CGPoint {
            CGPoint(
                x: origin.x + (CGFloat(x) - box[0]) * scale,
                y: origin.y + (CGFloat(y) - box[1]) * scale
            )
        }
        for shape in shapes {
            var path = Path()
            for segment in shape.path {
                switch segment {
                case let .move(x, y):
                    path.move(to: point(x, y))
                case let .line(x, y):
                    path.addLine(to: point(x, y))
                case let .curve(x1, y1, x2, y2, x, y):
                    path.addCurve(to: point(x, y), control1: point(x1, y1), control2: point(x2, y2))
                case .close:
                    path.closeSubpath()
                }
            }
            let opacity = Double(shape.opacity)
            if let fill = shape.fill {
                context.fill(path, with: .color(colour(fill).opacity(opacity)))
            }
            if let stroke = shape.stroke {
                let style = StrokeStyle(
                    lineWidth: CGFloat(shape.width) * scale,
                    lineCap: .round,
                    lineJoin: .round
                )
                context.stroke(path, with: .color(colour(stroke).opacity(opacity)), style: style)
            }
        }
    }

    private func colour(_ paint: MascotPaint) -> Color {
        switch paint {
        case let .rgb(value):
            Color(
                red: Double((value >> 16) & 0xff) / 255,
                green: Double((value >> 8) & 0xff) / 255,
                blue: Double(value & 0xff) / 255
            )
        case .inkSoft:
            Kiesel.inkSoft
        }
    }
}
