import SwiftUI

/// Design system. Colors, motion durations and radii are generated into
/// `DesignTokens.swift` from `design/tokens.json` (scripts/gen-tokens.py).
/// iOS uses the system font (SF Pro) so Dynamic Type keeps working.
enum DS {
    /// Type scale (`type` in tokens.json), mapped onto Dynamic Type text styles.
    enum Typography {
        static let display = Font.system(.largeTitle, design: .default).weight(.bold)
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

/// Card container used for the composer and the list.
struct DSCard<Content: View>: View {
    @ViewBuilder var content: Content

    var body: some View {
        content
            .background(DS.Colors.surface, in: RoundedRectangle(cornerRadius: DS.Radius.lg))
            .overlay(RoundedRectangle(cornerRadius: DS.Radius.lg).stroke(DS.Colors.border))
            .shadow(color: .black.opacity(0.03), radius: 2, y: 1)
    }
}

/// Round checkbox from the spec: border when open, filled success + check when done.
struct DSCheckbox: View {
    let isOn: Bool
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        ZStack {
            Circle()
                .strokeBorder(isOn ? .clear : DS.Colors.borderStrong, lineWidth: 2)
                .background(Circle().fill(isOn ? DS.Colors.success : .clear))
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
