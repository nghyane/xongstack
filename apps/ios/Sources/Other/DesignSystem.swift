import SwiftUI

/// Design system. Colors, motion and radii are generated into `DesignTokens.swift`
/// from `design/tokens.json` (scripts/gen-tokens.py).
/// iOS uses the system fonts (SF Pro / New York) so Dynamic Type keeps working.
///
/// Surfaces are measured from the reference (tokens.json `surface`):
/// raised = flat fill + ONE 1pt stroke, lighter at the top, darker at the bottom;
/// ghost = transparent + uniform 1pt hairline. No shadows, no inner light, no glow.
enum DS {
    /// Type scale (`type` in tokens.json), mapped onto Dynamic Type text styles.
    enum Typography {
        /// Editorial serif (New York, the system serif) — scales with Dynamic Type.
        static let display = Font.system(size: 40, weight: .regular, design: .serif)
        static let brand = Font.system(.title3, design: .serif).weight(.semibold)
        static let title = Font.system(.headline).weight(.semibold)
        static let body = Font.system(.body)
        static let callout = Font.system(.subheadline).weight(.medium)
        static let caption = Font.system(.caption)
        /// Uppercase label; apply `.tracking(DS.Typography.overlineTracking)` (0.3em).
        static let overline = Font.system(.caption).weight(.medium)
        static let overlineTracking: CGFloat = 3.6
    }
}

extension DS.Motion {
    /// Standard UI animation, or a short fade when Reduce Motion is on.
    static func standard(reduceMotion: Bool) -> Animation {
        reduceMotion ? .easeInOut(duration: 0.1) : .snappy(duration: base)
    }

    /// Slight overshoot for "pop" feedback (checkbox, star).
    static func pop(reduceMotion: Bool) -> Animation {
        reduceMotion ? .easeInOut(duration: 0.1) : .spring(response: base * 1.6, dampingFraction: 0.6)
    }
}

// MARK: - Surfaces

extension View {
    /// Raised surface: flat fill + one 1pt gradient stroke. `focus` swaps the stroke
    /// for a solid color of the same width (focus / error); nothing else changes.
    func dsSurface<S: InsettableShape>(in shape: S, focus: Color? = nil) -> some View {
        background(shape.fill(DS.Colors.raisedFill))
            .overlay(
                shape.strokeBorder(
                    focus.map { AnyShapeStyle($0) }
                        ?? AnyShapeStyle(LinearGradient(colors: [DS.Colors.strokeTop, DS.Colors.strokeBottom], startPoint: .top, endPoint: .bottom)),
                    lineWidth: DS.Surface.strokeWidth
                )
            )
    }

    /// Ghost control: transparent with a uniform 1pt hairline (chips, icon buttons).
    func dsGhost<S: InsettableShape>(in shape: S) -> some View {
        overlay(shape.strokeBorder(DS.Colors.hairline, lineWidth: DS.Surface.strokeWidth))
    }
}

/// Primary action: cream fill (textPrimary), black label. Disabled keeps the shape and
/// becomes a ghost with a tertiary label — never the enabled style at lower opacity.
struct DSPrimaryButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        DSPrimaryButton(configuration: configuration)
    }
}

private struct DSPrimaryButton: View {
    let configuration: ButtonStyle.Configuration
    @Environment(\.isEnabled) private var isEnabled

    var body: some View {
        configuration.label
            .font(DS.Typography.callout)
            .foregroundStyle(isEnabled ? DS.Colors.onPrimary : DS.Colors.textTertiary)
            .padding(.horizontal, 16)
            .frame(height: 40)
            .background(Capsule().fill(isEnabled ? DS.Colors.textPrimary : .clear))
            // Disabled sits on the input surface: ring in strokeTop (the page hairline vanishes there).
            .overlay(Capsule().strokeBorder(isEnabled ? .clear : DS.Colors.strokeTop, lineWidth: DS.Surface.strokeWidth))
            .opacity(configuration.isPressed ? 0.85 : 1)
            .animation(.snappy(duration: DS.Motion.fast), value: configuration.isPressed)
    }
}

/// The reference page: black with a faint neutral sheen at the top. Background only.
struct DSBackdrop: View {
    var body: some View {
        LinearGradient(colors: [DS.Colors.backdropSheen, DS.Colors.background], startPoint: .top, endPoint: UnitPoint(x: 0.5, y: 0.4))
        .background(DS.Colors.background)
        .ignoresSafeArea()
    }
}

/// Round checkbox: 1pt `control` ring when open (>= 3:1), cream fill + black check when done.
struct DSCheckbox: View {
    let isOn: Bool
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        ZStack {
            Circle()
                .fill(isOn ? DS.Colors.textPrimary : .clear)
                .overlay(Circle().strokeBorder(isOn ? .clear : DS.Colors.control, lineWidth: DS.Surface.strokeWidth))
            Image(systemName: "checkmark")
                .font(.system(size: 11, weight: .bold))
                .foregroundStyle(DS.Colors.onPrimary)
                .scaleEffect(isOn ? 1 : (reduceMotion ? 1 : 0.4))
                .opacity(isOn ? 1 : 0)
        }
        .frame(width: 22, height: 22)
        .animation(DS.Motion.pop(reduceMotion: reduceMotion), value: isOn)
    }
}
