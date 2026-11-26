import SwiftUI
import UIKit

/// Design tokens mirrored from `design/tokens.json`. Change tokens there first.
/// iOS uses the system font (SF Pro) so Dynamic Type and accessibility sizes keep working.
enum DS {
    enum Colors {
        static let background = dynamic(0xF7F7F8, 0x0F0F12)
        static let surface = dynamic(0xFFFFFF, 0x19191E)
        static let surfaceHover = dynamic(0xF7F7FA, 0x202027)
        static let border = dynamic(0xE6E6EB, 0x27272E)
        static let borderStrong = dynamic(0xD4D4DB, 0x36363F)
        static let textPrimary = dynamic(0x17171C, 0xEDEDF2)
        static let textSecondary = dynamic(0x62626E, 0xA3A3AF)
        static let textTertiary = dynamic(0x9C9CA8, 0x6C6C78)
        static let accent = dynamic(0x5B5BD6, 0x7B7BF0)
        static let accentSoft = dynamic(0xEDEDFC, 0x23233D)
        static let onAccent = Color.white
        static let success = dynamic(0x2F9E6E, 0x3DBF85)
        static let danger = dynamic(0xE5484D, 0xF2555A)
        static let star = dynamic(0xF5A524, 0xF7B547)

        private static func dynamic(_ light: UInt32, _ dark: UInt32) -> Color {
            Color(UIColor { $0.userInterfaceStyle == .dark ? UIColor(hex: dark) : UIColor(hex: light) })
        }
    }

    /// Type scale (`type` in tokens.json), mapped onto Dynamic Type text styles.
    enum Typography {
        static let display = Font.system(.largeTitle, design: .default).weight(.bold)
        static let title = Font.system(.headline).weight(.semibold)
        static let body = Font.system(.body)
        static let callout = Font.system(.subheadline).weight(.medium)
        static let caption = Font.system(.caption)
        static let overline = Font.system(.caption2).weight(.semibold)
    }

    enum Radius {
        static let sm: CGFloat = 6
        static let md: CGFloat = 10
        static let lg: CGFloat = 14
    }
}

private extension UIColor {
    convenience init(hex: UInt32) {
        self.init(
            red: CGFloat((hex >> 16) & 0xFF) / 255,
            green: CGFloat((hex >> 8) & 0xFF) / 255,
            blue: CGFloat(hex & 0xFF) / 255,
            alpha: 1
        )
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

    var body: some View {
        ZStack {
            Circle()
                .strokeBorder(isOn ? .clear : DS.Colors.borderStrong, lineWidth: 2)
                .background(Circle().fill(isOn ? DS.Colors.success : .clear))
            if isOn {
                Image(systemName: "checkmark")
                    .font(.system(size: 11, weight: .bold))
                    .foregroundStyle(DS.Colors.onAccent)
            }
        }
        .frame(width: 22, height: 22)
        .animation(.snappy(duration: 0.15), value: isOn)
    }
}
