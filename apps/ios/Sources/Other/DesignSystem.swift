import SwiftUI

/// Design system. Colors, motion durations and radii are generated into
/// `DesignTokens.swift` from `design/tokens.json` (scripts/gen-tokens.py).
/// iOS uses the system font (SF Pro) so Dynamic Type keeps working.
enum DS {
    /// Type scale (`type` in tokens.json), mapped onto Dynamic Type text styles.
    enum Typography {
        /// Editorial serif (New York, the system serif) — scales with Dynamic Type.
        static let display = Font.system(.largeTitle, design: .serif)
        static let brand = Font.system(.title3, design: .serif).weight(.semibold)
        static let title = Font.system(.headline).weight(.semibold)
        static let body = Font.system(.body)
        static let callout = Font.system(.subheadline).weight(.medium)
        static let caption = Font.system(.caption)
        static let overline = Font.system(.caption2).weight(.semibold)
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

// MARK: - Depth

/// Raised "tactile" surface for content (cards, inputs): lit gradient, rim highlight,
/// hairline and layered shadow from `DS.Elevation` (tokens.json → elevation).
struct DSRaised<S: InsettableShape>: ViewModifier {
    let shape: S
    @Environment(\.colorScheme) private var scheme

    func body(content: Content) -> some View {
        let layers = DS.Elevation.raised(scheme)
        let outer = layers.filter { !$0.inset }
        let inner = layers.filter(\.inset)
        content
            .background(
                // No stroke: the edge is light — inner rim (top) + inner shade (bottom).
                shape.fill(
                    inner.reduce(AnyShapeStyle(LinearGradient(colors: [DS.Colors.elevTop, DS.Colors.elevBottom], startPoint: .top, endPoint: .bottom))) { style, l in
                        AnyShapeStyle(style.shadow(.inner(color: l.color, radius: l.blur / 2, x: l.x, y: l.y)))
                    }
                )
            )
            .background(
                ZStack {
                    ForEach(Array(outer.enumerated()), id: \.offset) { _, layer in
                        shape.fill(DS.Colors.elevBottom)
                            .shadow(color: layer.color, radius: layer.blur / 2, x: layer.x, y: layer.y)
                    }
                }
            )
    }
}

extension View {
    func dsRaised<S: InsettableShape>(in shape: S) -> some View {
        modifier(DSRaised(shape: shape))
    }

    /// Controls that float above content. iOS 26+: native Liquid Glass (refraction,
    /// specular highlights, Reduce Transparency handled by the system). Earlier: raised.
    @ViewBuilder
    func dsFloating<S: InsettableShape>(in shape: S, tint: Color? = nil) -> some View {
        if #available(iOS 26.0, *) {
            if let tint {
                glassEffect(.regular.tint(tint).interactive(), in: shape)
            } else {
                glassEffect(.regular.interactive(), in: shape)
            }
        } else {
            dsRaised(in: shape)
        }
    }

    /// Primary action. iOS 26+: `.glassProminent`; earlier: lit accent gradient + glow.
    @ViewBuilder
    func dsPrimaryButton() -> some View {
        if #available(iOS 26.0, *) {
            buttonStyle(.glassProminent).tint(DS.Colors.accentSolid)
        } else {
            buttonStyle(DSAccentButtonStyle())
        }
    }
}

struct DSAccentButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        DSAccentButton(configuration: configuration)
    }
}

/// Enabled: lit accent gradient + inner rim/shade + colored glow (no stroke).
/// Disabled: recessed into the surface with a muted label — never a faded enabled button.
private struct DSAccentButton: View {
    let configuration: ButtonStyle.Configuration
    @Environment(\.isEnabled) private var isEnabled

    var body: some View {
        configuration.label
            .font(DS.Typography.callout)
            .foregroundStyle(isEnabled ? DS.Colors.onAccent : DS.Colors.textTertiary)
            .padding(.horizontal, 16)
            .frame(height: 40)
            .background(
                Capsule().fill(
                    isEnabled
                        ? AnyShapeStyle(
                            LinearGradient(colors: [DS.Colors.accentTop, DS.Colors.accentBottom], startPoint: .top, endPoint: .bottom)
                                .shadow(.inner(color: .white.opacity(0.28), radius: 0, x: 0, y: 1))
                                .shadow(.inner(color: .black.opacity(0.22), radius: 0, x: 0, y: -1))
                        )
                        : AnyShapeStyle(
                            DS.Colors.recessed
                                .shadow(.inner(color: DS.Colors.shadow.opacity(0.25), radius: 1.5, x: 0, y: 1))
                        )
                )
            )
            .shadow(color: isEnabled ? DS.Colors.glow.opacity(0.35) : .clear, radius: 7, y: 4)
            .scaleEffect(configuration.isPressed ? 0.97 : 1)
            .animation(.snappy(duration: DS.Motion.fast), value: configuration.isPressed)
    }
}

/// Ambient light behind the screen so depth reads (see docs/LESSONS.md F1).
struct DSBackdrop: View {
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        ZStack {
            DS.Colors.background
            RadialGradient(
                colors: [DS.Colors.glow.opacity(DS.Elevation.glowAlpha(scheme)), .clear],
                center: .topLeading,
                startRadius: 0,
                endRadius: 420
            )
            RadialGradient(
                colors: [DS.Colors.glow.opacity(DS.Elevation.glowAlpha(scheme) * 0.7), .clear],
                center: .topTrailing,
                startRadius: 0,
                endRadius: 320
            )
        }
        .ignoresSafeArea()
    }
}

/// Round checkbox from the spec: border when open, filled success + check when done.
struct DSCheckbox: View {
    let isOn: Bool
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        ZStack {
            Circle()
                // Recessed well; the 2pt ring stays because the boundary must meet 3:1.
                .fill(isOn ? DS.Colors.success : DS.Colors.background.opacity(0.6))
                .overlay(Circle().strokeBorder(isOn ? .clear : DS.Colors.borderStrong, lineWidth: 2))
                .overlay(
                    Circle()
                        .stroke(Color.black.opacity(isOn ? 0 : 0.12), lineWidth: 2)
                        .blur(radius: 1)
                        .offset(y: 1)
                        .mask(Circle())
                )
            Image(systemName: "checkmark")
                .font(.system(size: 11, weight: .bold))
                .foregroundStyle(DS.Colors.onSuccess)
                .scaleEffect(isOn ? 1 : (reduceMotion ? 1 : 0.4))
                .opacity(isOn ? 1 : 0)
        }
        .frame(width: 22, height: 22)
        .animation(DS.Motion.pop(reduceMotion: reduceMotion), value: isOn)
    }
}
