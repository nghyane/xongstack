// Design tokens. The same names and values live in crates/ui/src/tokens.rs and
// apps/android/.../DesignTokens.kt: change all three together. Meaning: docs/DESIGN.md.
import SwiftUI
import UIKit

extension DS {
    /// Colour roles; each resolves to the light or dark value from the trait collection.
    enum Colors {
        static let canvas = Color(light: 0xF7F7F8FF, dark: 0x09090BFF)
        static let surface = Color(light: 0xFFFFFFFF, dark: 0x111113FF)
        static let raised = Color(light: 0xFFFFFFFF, dark: 0x19191CFF)
        static let hover = Color(light: 0xF4F4F5FF, dark: 0x1B1B1EFF)
        static let canvasHover = Color(light: 0xEDEDEFFF, dark: 0x151517FF)
        static let selected = Color(light: 0xEDEDEFFF, dark: 0x232327FF)
        static let border = Color(light: 0xE7E7EAFF, dark: 0x232327FF)
        static let text = Color(light: 0x18181BFF, dark: 0xEDEDEFFF)
        static let textSecondary = Color(light: 0x6B6B74FF, dark: 0xA1A1AAFF)
        static let textTertiary = Color(light: 0x8E8E97FF, dark: 0x71717AFF)
        static let icon = Color(light: 0x71717AFF, dark: 0x8B8B94FF)
        static let control = Color(light: 0x82828BFF, dark: 0x71717AFF)
        static let accent = Color(light: 0x18181BFF, dark: 0xEDEDEFFF)
        static let accentText = Color(light: 0x18181BFF, dark: 0xEDEDEFFF)
        static let onAccent = Color(light: 0xFFFFFFFF, dark: 0x111113FF)
        static let star = Color(light: 0xB47200FF, dark: 0xF2B33DFF)
        static let danger = Color(light: 0xD1343FFF, dark: 0xFF6B6BFF)
        static let scrim = Color(light: 0x18181B33, dark: 0x00000099)
        static let brand = Color(light: 0x2C7A5AFF, dark: 0x2C7A5AFF)
        static let onBrand = Color(light: 0xFFFFFFFF, dark: 0xFFFFFFFF)
        static let done = Color(light: 0x2C7A5AFF, dark: 0x4FAE86FF)
        static let onDone = Color(light: 0xFFFFFFFF, dark: 0x0B1A12FF)
        static let starFill = Color(light: 0xA35F00FF, dark: 0xA35F00FF)
        static let dangerFill = Color(light: 0xC42B36FF, dark: 0xC42B36FF)
        static let onFill = Color(light: 0xFFFFFFFF, dark: 0xFFFFFFFF)
    }

    struct TypeRole {
        let size: CGFloat
        let lineHeight: CGFloat
        let weight: Int
    }

    /// Be Vietnam Pro on desktop/Android; iOS uses it for display text and SF Pro (Dynamic Type) for the rest.
    enum Typescale {
        static let display = TypeRole(size: 28, lineHeight: 34, weight: 600)
        static let headline = TypeRole(size: 17, lineHeight: 24, weight: 600)
        static let body = TypeRole(size: 15, lineHeight: 22, weight: 400)
        static let callout = TypeRole(size: 14, lineHeight: 20, weight: 400)
        static let calloutStrong = TypeRole(size: 14, lineHeight: 20, weight: 500)
        static let caption = TypeRole(size: 12, lineHeight: 16, weight: 400)
        static let captionStrong = TypeRole(size: 12, lineHeight: 16, weight: 500)
    }

    enum Motion {
        static let fast: Double = 0.12
        static let base: Double = 0.2
        static let slow: Double = 0.32
    }

    enum Radius {
        static let xs: CGFloat = 6
        static let sm: CGFloat = 8
        static let md: CGFloat = 10
        static let lg: CGFloat = 16
        static let full: CGFloat = 999
    }

    /// Icon size and stroke (pt); the icons: Assets.xcassets/Icons.
    enum Icon {
        static let size: CGFloat = 16
        static let stroke: CGFloat = 1.5
        static let checkSize: CGFloat = 12
        static let checkStroke: CGFloat = 1.75
    }

    /// Keylines and sizes. Text keyline = rowPad + leading + gap.
    enum Layout {
        static let windowGap: CGFloat = 8
        static let minWidth: CGFloat = 640
        static let minHeight: CGFloat = 520
        static let compactBreak: CGFloat = 860
        static let sidebar: CGFloat = 232
        static let sidebarCompact: CGFloat = 60
        static let sidebarPad: CGFloat = 12
        static let navRow: CGFloat = 32
        static let contentMax: CGFloat = 680
        static let contentPad: CGFloat = 40
        static let contentPadCompact: CGFloat = 20
        static let headerTop: CGFloat = 56
        static let sectionGap: CGFloat = 24
        static let row: CGFloat = 44
        static let groupRow: CGFloat = 36
        static let rowPad: CGFloat = 10
        static let leading: CGFloat = 20
        static let gap: CGFloat = 12
        static let tight: CGFloat = 4
        static let stack: CGFloat = 8
        static let control: CGFloat = 28
        static let button: CGFloat = 32
        static let buttonSm: CGFloat = 28
        static let kbd: CGFloat = 20
        static let checkbox: CGFloat = 20
        static let icon: CGFloat = 16
        static let iconSm: CGFloat = 14
        static let ring: CGFloat = 16
        static let emptyIcon: CGFloat = 52
        static let composer: CGFloat = 52
        static let dockBottom: CGFloat = 20
        static let toast: CGFloat = 44
        static let palette: CGFloat = 600
        static let paletteTop: CGFloat = 120
        static let paletteInput: CGFloat = 52
        static let paletteRow: CGFloat = 40
        static let paletteMaxRows: CGFloat = 8
        static let toolbar: CGFloat = 56
        static let pageTop: CGFloat = 24
        static let chip: CGFloat = 32
        static let headerGap: CGFloat = 20
        static let search: CGFloat = 240
    }
}

extension Color {
    /// 0xRRGGBBAA for light and dark appearance. `nonisolated`: UIKit calls the provider on
    /// whichever thread resolves traits, not only the main actor.
    nonisolated init(light: UInt32, dark: UInt32) {
        self.init(UIColor { traits in
            UIColor(rgba: traits.userInterfaceStyle == .dark ? dark : light)
        })
    }
}

extension UIColor {
    nonisolated convenience init(rgba: UInt32) {
        self.init(
            red: CGFloat((rgba >> 24) & 0xFF) / 255,
            green: CGFloat((rgba >> 16) & 0xFF) / 255,
            blue: CGFloat((rgba >> 8) & 0xFF) / 255,
            alpha: CGFloat(rgba & 0xFF) / 255
        )
    }
}
