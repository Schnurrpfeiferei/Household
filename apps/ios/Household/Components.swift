import SwiftUI
import UIKit

// The Kiesel components. They hold no state: what is selected or ticked comes
// from the caller. Every value comes from design/tokens.json, through the
// generated `Kiesel` enum.

extension Color {
    /// A colour that follows the light or dark appearance, from `0xrrggbb`.
    init(light: UInt32, dark: UInt32) {
        self.init(uiColor: UIColor { traits in
            let rgb = traits.userInterfaceStyle == .dark ? dark : light
            return UIColor(
                red: CGFloat((rgb >> 16) & 0xff) / 255,
                green: CGFloat((rgb >> 8) & 0xff) / 255,
                blue: CGFloat(rgb & 0xff) / 255,
                alpha: 1
            )
        })
    }
}

/// A line icon of the design system. Decorative: the text beside it, or the
/// control's name, says what it means.
struct KIcon: View {
    let name: String
    var size: CGFloat = Kiesel.Size.icon

    var body: some View {
        Image("icon-\(name)")
            .resizable()
            .frame(width: size, height: size)
            .accessibilityHidden(true)
    }
}

extension View {
    func noteStyle() -> some View {
        font(Kiesel.TextStyle.note).foregroundStyle(Kiesel.inkSoft)
    }

    func metaStyle() -> some View {
        font(Kiesel.TextStyle.meta).foregroundStyle(Kiesel.inkSoft)
    }

    fileprivate func lifted() -> some View {
        shadow(color: Kiesel.shadow.opacity(0.12), radius: 14, y: 8)
    }
}

enum ButtonKind {
    case solid, quiet, outline
}

/// A pill. Disabled ones are dashed; their label says why.
struct KButtonStyle: ButtonStyle {
    var kind: ButtonKind = .solid
    var small = false
    var fill = false

    func makeBody(configuration: Configuration) -> some View {
        Pill(style: self, configuration: configuration)
    }

    private struct Pill: View {
        @Environment(\.isEnabled) private var isEnabled
        @Environment(\.accessibilityReduceMotion) private var reduceMotion
        let style: KButtonStyle
        let configuration: ButtonStyleConfiguration

        var body: some View {
            configuration.label
                .font(Kiesel.TextStyle.label)
                .foregroundStyle(foreground)
                .padding(.horizontal, style.small ? Kiesel.Space.s4 : Kiesel.Space.s5)
                .frame(maxWidth: style.fill ? .infinity : nil)
                .frame(minHeight: style.small ? Kiesel.Size.controlSmall : Kiesel.Size.control)
                .background(background, in: Capsule())
                .overlay {
                    if !isEnabled {
                        Capsule().strokeBorder(
                            Kiesel.control,
                            style: StrokeStyle(lineWidth: 1.5, dash: [5, 3])
                        )
                    } else if style.kind == .outline {
                        Capsule().strokeBorder(Kiesel.control, lineWidth: 1.5)
                    }
                }
                .contentShape(Capsule())
                .scaleEffect(configuration.isPressed && !reduceMotion ? 0.97 : 1)
                .animation(.easeOut(duration: Kiesel.press), value: configuration.isPressed)
        }

        private var foreground: Color {
            if !isEnabled { return Kiesel.inkSoft }
            return style.kind == .solid ? Kiesel.onInverse : Kiesel.ink
        }

        private var background: Color {
            if !isEnabled { return .clear }
            switch style.kind {
            case .solid: return Kiesel.inverse
            case .quiet: return Kiesel.sunken
            case .outline: return .clear
            }
        }
    }
}

struct KIconButton: View {
    let icon: String
    let label: String
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            KIcon(name: icon)
                .foregroundStyle(Kiesel.ink)
                .frame(width: Kiesel.Size.control, height: Kiesel.Size.control)
                .background(Kiesel.surface, in: Circle())
                .lifted()
        }
        .buttonStyle(.plain)
        .accessibilityLabel(label)
    }
}

struct KCard<Content: View>: View {
    var flat = false
    @ViewBuilder var content: Content

    var body: some View {
        let shape = RoundedRectangle(cornerRadius: Kiesel.Radius.large)
        let card = VStack(alignment: .leading, spacing: Kiesel.Space.s3) { content }
            .padding(Kiesel.Space.s5)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(Kiesel.surface, in: shape)
        if flat {
            card.overlay(shape.strokeBorder(Kiesel.line, lineWidth: 1))
        } else {
            card.lifted()
        }
    }
}

/// One item on a soft shape, with a count in its corner.
struct KPebble<Content: View>: View {
    let count: String
    let unit: String
    let area: Color
    let wash: Color
    @ViewBuilder var content: Content

    var body: some View {
        VStack(spacing: Kiesel.Space.s2) { content }
            .padding(EdgeInsets(
                top: Kiesel.Space.s6, leading: Kiesel.Space.s5,
                bottom: Kiesel.Space.s5, trailing: Kiesel.Space.s5
            ))
            .frame(maxWidth: .infinity)
            .background(Kiesel.surface, in: UnevenRoundedRectangle(cornerRadii: Kiesel.pebble))
            .lifted()
            .overlay(alignment: .topTrailing) {
                KToken(count: count, unit: unit, area: area, wash: wash)
                    .offset(x: Kiesel.Space.s1, y: -Kiesel.Space.s2)
            }
    }
}

/// A count with its unit written out.
struct KToken: View {
    let count: String
    let unit: String
    let area: Color
    let wash: Color

    var body: some View {
        VStack(spacing: 0) {
            Text(count).font(Kiesel.TextStyle.body.bold())
            Text(unit).font(Kiesel.TextStyle.meta)
        }
        .foregroundStyle(area)
        .padding(.horizontal, Kiesel.Space.s2)
        .frame(minWidth: Kiesel.Space.s7, minHeight: Kiesel.Space.s7)
        .background(wash, in: RoundedRectangle(cornerRadius: Kiesel.Radius.medium))
        .accessibilityElement(children: .combine)
    }
}

/// Names an area with an icon and a word. Not a button.
struct KChip: View {
    let icon: String
    let label: String
    let area: Color
    let wash: Color

    var body: some View {
        HStack(spacing: Kiesel.Space.s2) {
            KIcon(name: icon, size: 14)
            Text(label).font(Kiesel.TextStyle.label)
        }
        .foregroundStyle(area)
        .padding(.horizontal, Kiesel.Space.s3)
        .padding(.vertical, Kiesel.Space.s1)
        .background(wash, in: Capsule())
    }
}

/// The whole row toggles. Used as a `ToggleStyle`, so it is announced as one.
struct KCheckStyle: ToggleStyle {
    let amount: String

    func makeBody(configuration: Configuration) -> some View {
        let done = configuration.isOn
        let box = RoundedRectangle(cornerRadius: Kiesel.Space.s2)
        return Button {
            configuration.isOn.toggle()
        } label: {
            HStack(spacing: Kiesel.Space.s3) {
                ZStack {
                    box.fill(done ? Kiesel.inverse : Color.clear)
                    box.strokeBorder(done ? Kiesel.inverse : Kiesel.control, lineWidth: 1.5)
                    if done {
                        KIcon(name: "tick", size: Kiesel.Space.s4)
                            .foregroundStyle(Kiesel.onInverse)
                    }
                }
                .frame(width: Kiesel.Space.s5, height: Kiesel.Space.s5)
                configuration.label
                    .font(Kiesel.TextStyle.body)
                    .strikethrough(done)
                    .foregroundStyle(done ? Kiesel.inkSoft : Kiesel.ink)
                Spacer()
                Text(amount).metaStyle()
            }
            .frame(minHeight: Kiesel.Size.row)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(done ? .isSelected : [])
    }
}

/// A visible label above its field; an error adds an icon and text.
struct KField: View {
    let label: String
    @Binding var text: String
    var error: String?
    /// Hides what is typed. For passwords.
    var secret = false
    @FocusState private var focused: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: Kiesel.Space.s2) {
            Text(label).font(Kiesel.TextStyle.label)
            Group {
                if secret {
                    SecureField("", text: $text)
                } else {
                    TextField("", text: $text)
                }
            }
                .font(Kiesel.TextStyle.body)
                .focused($focused)
                .padding(.horizontal, Kiesel.Space.s4)
                .frame(minHeight: Kiesel.Size.control)
                .background(Kiesel.surface, in: RoundedRectangle(cornerRadius: Kiesel.Radius.small))
                .overlay(
                    RoundedRectangle(cornerRadius: Kiesel.Radius.small)
                        .strokeBorder(outline, lineWidth: focused || error != nil ? 2 : 1.5)
                )
                .accessibilityLabel(label)
            if let error {
                HStack(spacing: Kiesel.Space.s2) {
                    KIcon(name: "warn")
                    Text(error).font(Kiesel.TextStyle.label)
                }
                .foregroundStyle(Kiesel.danger)
            }
        }
    }

    private var outline: Color {
        if focused { return Kiesel.focus }
        return error == nil ? Kiesel.control : Kiesel.danger
    }
}

/// The track of a segmented control or week strip.
struct KTrack<Content: View>: View {
    @ViewBuilder var content: Content

    var body: some View {
        HStack(spacing: Kiesel.Space.s1) { content }
            .padding(Kiesel.Space.s1)
            .background(Kiesel.sunken, in: Capsule())
    }
}

/// A track for many choices, one per line.
struct KColumnTrack<Content: View>: View {
    @ViewBuilder var content: Content

    var body: some View {
        VStack(spacing: Kiesel.Space.s1) { content }
            .padding(Kiesel.Space.s1)
            .background(Kiesel.sunken, in: RoundedRectangle(cornerRadius: Kiesel.Radius.large))
    }
}

/// One choice of a track; the selected one is filled.
struct KChoice<Content: View>: View {
    let selected: Bool
    var minHeight: CGFloat = Kiesel.Size.segment
    let action: () -> Void
    @ViewBuilder var content: Content

    var body: some View {
        Button(action: action) {
            content
                .foregroundStyle(selected ? Kiesel.onInverse : Kiesel.inkSoft)
                .frame(minHeight: minHeight)
                .background(selected ? Kiesel.inverse : Color.clear, in: Capsule())
                .contentShape(Capsule())
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(selected ? .isSelected : [])
    }
}

/// Progress, which the caller must also state in text.
struct KMeter: View {
    let fraction: CGFloat
    let name: String
    let area: Color

    var body: some View {
        GeometryReader { space in
            ZStack(alignment: .leading) {
                Capsule().fill(Kiesel.sunken)
                Capsule().fill(area).frame(width: space.size.width * min(max(fraction, 0), 1))
                Capsule().strokeBorder(Kiesel.line, lineWidth: 1)
            }
        }
        .frame(height: 10)
        .accessibilityElement()
        .accessibilityLabel(name)
        .accessibilityValue(Text(Double(fraction), format: .percent.precision(.fractionLength(0))))
    }
}

/// The inverse card that holds one suggestion.
struct KHint<Content: View>: View {
    @ViewBuilder var content: Content

    var body: some View {
        VStack(alignment: .leading, spacing: Kiesel.Space.s3) { content }
            .foregroundStyle(Kiesel.onInverse)
            .padding(Kiesel.Space.s4)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(Kiesel.inverse, in: RoundedRectangle(cornerRadius: Kiesel.Radius.medium))
    }
}

/// Places views in rows, starting a new row when one is full.
struct Flow: Layout {
    var spacing: CGFloat = Kiesel.Space.s3

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let width = proposal.width ?? .infinity
        let frames = arrange(subviews, width: width)
        let used = frames.map(\.maxX).max() ?? 0
        return CGSize(width: min(used, width), height: frames.map(\.maxY).max() ?? 0)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        for (view, frame) in zip(subviews, arrange(subviews, width: bounds.width)) {
            view.place(
                at: CGPoint(x: bounds.minX + frame.minX, y: bounds.minY + frame.minY),
                proposal: ProposedViewSize(frame.size)
            )
        }
    }

    private func arrange(_ subviews: Subviews, width: CGFloat) -> [CGRect] {
        var frames: [CGRect] = []
        var x: CGFloat = 0
        var y: CGFloat = 0
        var rowHeight: CGFloat = 0
        for view in subviews {
            let size = view.sizeThatFits(ProposedViewSize(width: width, height: nil))
            if x > 0 && x + size.width > width {
                x = 0
                y += rowHeight + spacing
                rowHeight = 0
            }
            frames.append(CGRect(origin: CGPoint(x: x, y: y), size: size))
            x += size.width + spacing
            rowHeight = max(rowHeight, size.height)
        }
        return frames
    }
}
