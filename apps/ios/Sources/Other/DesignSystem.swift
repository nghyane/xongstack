import SwiftUI

/// iOS design system (docs/DESIGN.md) on top of the generated tokens in `DesignTokens.swift`:
/// `DS.Colors`, `DS.Typescale`, `DS.Radius`, `DS.Layout`, `DS.Motion` ← design/tokens.json
/// (scripts/gen-tokens.py — never edit that file). Colours are light/dark pairs that follow
/// the system appearance.
///
/// Brand "xong" (= done): the completed checkbox is the logo (app icon; in-app only the
/// celebration uses `DSBrandMark`, the name is the text wordmark). Monochrome UI:
/// `accent` is the text colour and marks what the user acts on (primary button, focus);
/// `done` / `onDone` paint finished things (checkbox, progress pie); the lime `brand` is
/// kept for identity moments (app icon, celebration). Icons use the `icon` tone; the other
/// hues are `star` (the star itself) and `danger` (errors, delete); filled action
/// backgrounds use `starFill` / `dangerFill` with `onFill`.
/// Depth comes from tone: content sits on `surface` without borders; only floating layers
/// (composer pill, toast, menus, the row being renamed) are `raised` + 1pt ring + soft shadow
/// (`dsOverlaySurface`). No gradients, no shadows on anything else.
enum DS {
    /// Type roles (`DS.Typescale`). Display text (list title, empty-state headline, wordmark)
    /// is Be Vietnam Pro (bundled: Resources/Fonts, `UIAppFonts`); everything else is SF Pro
    /// on text styles. Both scale with Dynamic Type. Weights come from the tokens; SF sizes
    /// are the nearest iOS text style (body 17).
    enum Typography {
        /// List title (the navigation large title uses the same face, see `TodoApp`).
        static let display = brand(DS.Typescale.display, relativeTo: .title)
        /// Empty-state title.
        static let headline = brand(DS.Typescale.headline, relativeTo: .headline)
        /// Task titles, text fields.
        static let body = Font.body.weight(weight(DS.Typescale.body))
        /// Subtitle, chips, toast.
        static let callout = Font.subheadline.weight(weight(DS.Typescale.callout))
        /// Selected chip, buttons.
        static let calloutStrong = Font.subheadline.weight(weight(DS.Typescale.calloutStrong))
        /// Counts, hints, field errors.
        static let caption = Font.caption.weight(weight(DS.Typescale.caption))
        /// Group headers ("Đã xong").
        static let captionStrong = Font.caption.weight(weight(DS.Typescale.captionStrong))

        /// Be Vietnam Pro at the role's size and weight, scaled like `style`.
        static func brand(_ role: DS.TypeRole, relativeTo style: Font.TextStyle) -> Font {
            .custom(brandFontName(weight: role.weight), size: role.size, relativeTo: style)
        }

        /// PostScript name of the bundled Be Vietnam Pro face for a CSS weight.
        static func brandFontName(weight: Int) -> String {
            switch weight {
            case ..<450: "BeVietnamPro-Regular"
            case ..<550: "BeVietnamPro-Medium"
            case ..<650: "BeVietnamPro-SemiBold"
            default: "BeVietnamPro-Bold"
            }
        }

        /// CSS weight (400 / 500 / 600) → SF weight.
        static func weight(_ role: DS.TypeRole) -> Font.Weight {
            switch role.weight {
            case ..<350: .light
            case ..<450: .regular
            case ..<550: .medium
            case ..<650: .semibold
            default: .bold
            }
        }
    }

    /// Overlay shadow, from tokens.json `theme.*.shadow` (not generated for Swift): a wide
    /// soft layer plus a tight contact layer (none in dark). The token's 1px ring is the
    /// stroke drawn by `dsOverlaySurface`, the only user of these.
    enum Shadow {
        static let ambient = Color(light: 0x18181B29, dark: 0x000000B3)
        static let contact = Color(light: 0x18181B0A, dark: 0x00000000)
    }
}

/// iOS keylines. Desktop: `rowPad + leading + gap` puts text on one line. iOS: the screen
/// margin, a 22pt leading column (checkbox, chevron) and `gap` put text at 50, while every
/// control keeps a 44pt touch target around its glyph. The composer pill height is the
/// generated `DS.Layout.composer`, the progress ring `DS.Layout.ring`.
extension DS.Layout {
    /// Minimum touch target (HIG).
    static let touchTarget: CGFloat = 44
    /// Leading column: checkbox, group chevron, composer `+`.
    static let mobileLeading: CGFloat = 22
    /// Side margin of the screen: the iPhone layout margin, so content lines up with the
    /// navigation large title.
    static let screenPad: CGFloat = 16
    /// Where row text starts, measured from the screen edge.
    static let textKeyline: CGFloat = screenPad + mobileLeading + gap
    /// Room a 44pt hit area needs on each side of a 22pt glyph.
    static let touchSlack: CGFloat = (touchTarget - mobileLeading) / 2
}

extension DS.Motion {
    /// Layout changes (tokens.json `motion.easing.standard`, base), or a 100ms fade under
    /// Reduce Motion.
    static func standard(reduceMotion: Bool) -> Animation {
        reduceMotion ? .easeInOut(duration: 0.1) : .timingCurve(0.2, 0, 0, 1, duration: base)
    }

    /// Things arriving (toast, error line): `motion.easing.decelerate`, base.
    static func decelerate(reduceMotion: Bool) -> Animation {
        reduceMotion ? .easeInOut(duration: 0.1) : .timingCurve(0.05, 0.7, 0.1, 1, duration: base)
    }

    /// Slight overshoot for "pop" feedback (checkbox, star).
    static func pop(reduceMotion: Bool) -> Animation {
        reduceMotion ? .easeInOut(duration: 0.1) : .spring(response: base * 1.6, dampingFraction: 0.6)
    }

    /// Progress tween (slow, standard). Never animated under Reduce Motion.
    static func progress(reduceMotion: Bool) -> Animation? {
        reduceMotion ? nil : .timingCurve(0.2, 0, 0, 1, duration: slow)
    }
}

// MARK: - Surfaces

extension View {
    /// Floating layer (composer pill, toast, menus, the row being renamed): `raised` fill +
    /// 1pt stroke + soft shadow. `stroke` replaces the `border` colour (focus: `control`,
    /// error: `danger`). The only modifier that casts a shadow.
    func dsOverlaySurface<S: InsettableShape>(in shape: S, stroke: Color? = nil) -> some View {
        background {
            shape.fill(DS.Colors.raised)
                .shadow(color: DS.Shadow.ambient, radius: 16, y: 12)
                .shadow(color: DS.Shadow.contact, radius: 2, y: 2)
        }
        .overlay { shape.strokeBorder(stroke ?? DS.Colors.border, lineWidth: 1) }
    }
}

// MARK: - Buttons

/// The one main action of a view: `accent` fill, `onAccent` label. Disabled keeps the
/// shape with a `hover` fill and a tertiary label (never the enabled style at lower opacity).
struct DSPrimaryButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        DSButtonBody(configuration: configuration, kind: .primary)
    }
}

/// Text-only action ("Xoá hết", "Hoàn tác"): `accentText` label, `hover` fill while pressed.
struct DSGhostButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        DSButtonBody(configuration: configuration, kind: .ghost)
    }
}

/// Small round primary button for a single glyph (the composer's send arrow).
struct DSRoundButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        DSButtonBody(configuration: configuration, kind: .round)
    }
}

private struct DSButtonBody: View {
    enum Kind { case primary, ghost, round }

    let configuration: ButtonStyleConfiguration
    let kind: Kind
    @Environment(\.isEnabled) private var isEnabled

    var body: some View {
        shaped
            .opacity(kind != .ghost && configuration.isPressed ? 0.8 : 1)
            // 32pt button, 44pt hit area.
            .frame(minWidth: kind == .round ? DS.Layout.touchTarget : nil, minHeight: DS.Layout.touchTarget)
            .contentShape(Rectangle())
            .animation(.easeOut(duration: DS.Motion.fast), value: configuration.isPressed)
    }

    @ViewBuilder
    private var shaped: some View {
        if kind == .round {
            configuration.label
                .font(DS.Typography.calloutStrong)
                .foregroundStyle(foreground)
                .frame(width: DS.Layout.button, height: DS.Layout.button)
                .background(Circle().fill(fill))
        } else {
            configuration.label
                .font(DS.Typography.calloutStrong)
                .foregroundStyle(foreground)
                .padding(.horizontal, kind == .primary ? DS.Layout.gap : DS.Layout.stack)
                .frame(minHeight: DS.Layout.button)
                .background(RoundedRectangle(cornerRadius: DS.Radius.md).fill(fill))
        }
    }

    private var foreground: Color {
        guard isEnabled else { return DS.Colors.textTertiary }
        return kind == .ghost ? DS.Colors.accentText : DS.Colors.onAccent
    }

    private var fill: Color {
        if kind == .ghost { return configuration.isPressed ? DS.Colors.hover : .clear }
        return isEnabled ? DS.Colors.accent : DS.Colors.hover
    }
}

// MARK: - Controls

/// Round checkbox. Open: 1.5pt `control` ring (≥ 3:1). Done: `done` fill + `onDone` check
/// — exactly the brand mark. The fill fades (standard) and the check pops (spring).
/// Reduce Motion: fade only.
struct DSCheckbox: View {
    let isOn: Bool
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        let size = DS.Layout.mobileLeading
        ZStack {
            Circle()
                .strokeBorder(DS.Colors.control, lineWidth: 1.5)
                .opacity(isOn ? 0 : 1)
            Circle()
                .fill(DS.Colors.done)
                .opacity(isOn ? 1 : 0)
                .animation(DS.Motion.standard(reduceMotion: reduceMotion), value: isOn)
            DSCheckGlyph(size: size * DSBrandMark.checkRatio, color: DS.Colors.onDone)
                .scaleEffect(isOn || reduceMotion ? 1 : 0.4)
                .opacity(isOn ? 1 : 0)
                .animation(DS.Motion.pop(reduceMotion: reduceMotion), value: isOn)
        }
        .frame(width: size, height: size)
    }
}

/// The "done dot": a filled circle with a check at 60% of its size — the completed
/// checkbox, which is the logo. Default follows the theme (`done` / `onDone`); `identity`
/// is the fixed lime of the app icon (`brand` / `onBrand`).
/// One shape = one meaning: inside the app this shape means "this task is done", so use
/// it only for the celebration empty state. Never next to the app name — in-app branding
/// is the wordmark "xong" as text (Be Vietnam Pro SemiBold).
struct DSBrandMark: View {
    static let checkRatio: CGFloat = 0.6

    let size: CGFloat
    var identity: Bool = false

    var body: some View {
        ZStack {
            Circle().fill(identity ? DS.Colors.brand : DS.Colors.done)
            DSCheckGlyph(size: size * Self.checkRatio, color: identity ? DS.Colors.onBrand : DS.Colors.onDone)
        }
        .frame(width: size, height: size)
        .accessibilityHidden(true)
    }
}

/// Lucide "check" (`M20 6 9 17l-5-5` on a 24 grid, 2-unit round stroke) in a `size` box —
/// the same glyph as the desktop checkbox and the app icon.
private struct DSCheckGlyph: View {
    let size: CGFloat
    let color: Color

    var body: some View {
        let unit = size / 24
        Path { path in
            path.move(to: CGPoint(x: 20 * unit, y: 6 * unit))
            path.addLine(to: CGPoint(x: 9 * unit, y: 17 * unit))
            path.addLine(to: CGPoint(x: 4 * unit, y: 12 * unit))
        }
        .stroke(color, style: StrokeStyle(lineWidth: 2 * unit, lineCap: .round, lineJoin: .round))
        .frame(width: size, height: size)
    }
}

/// Filter chip, monochrome. Selected: `selected` fill, `text` label and icon. Otherwise
/// plain `textSecondary` text with an `icon`-tone glyph, no border. 32pt chip, 44pt hit area.
struct DSChip: View {
    let title: String
    let systemImage: String
    var count: Int? = nil
    let isSelected: Bool

    var body: some View {
        HStack(spacing: 6) {
            Image(systemName: systemImage)
                .foregroundStyle(isSelected ? DS.Colors.text : DS.Colors.icon)
            Text(title)
                .foregroundStyle(isSelected ? DS.Colors.text : DS.Colors.textSecondary)
            if let count {
                Text("\(count)")
                    .foregroundStyle(isSelected ? DS.Colors.textSecondary : DS.Colors.textTertiary)
            }
        }
        .font(isSelected ? DS.Typography.calloutStrong : DS.Typography.callout)
        .lineLimit(1)
        .padding(.horizontal, DS.Layout.gap)
        .frame(minHeight: DS.Layout.button)
        .background(Capsule().fill(isSelected ? DS.Colors.selected : .clear))
        .frame(minHeight: DS.Layout.touchTarget)
        .contentShape(Rectangle())
    }
}

/// Completion pie (`DS.Layout.ring`): a thin `control` outline with the done share filled
/// in `done` from 12 o'clock, inset from the outline (desktop `pie_canvas`). A pie reads
/// as progress; a bare arc reads as "loading". Tweens (slow) except under Reduce Motion.
struct DSProgressRing: View {
    let value: Double
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    private static let stroke: CGFloat = 1.5
    /// Pie diameter: inside the outline with a 1.5pt gap.
    private static let pie: CGFloat = DS.Layout.ring - 2 * (stroke + 1.5)

    var body: some View {
        let clamped = min(max(value, 0), 1)
        ZStack {
            Circle()
                .strokeBorder(DS.Colors.control, lineWidth: Self.stroke)
            // A circle of half the pie's diameter stroked as wide as the pie's radius
            // covers the whole disc; trimming it leaves the wedge.
            Circle()
                .trim(from: 0, to: CGFloat(clamped))
                .stroke(DS.Colors.done, lineWidth: Self.pie / 2)
                .frame(width: Self.pie / 2, height: Self.pie / 2)
                .rotationEffect(.degrees(-90))
        }
        .frame(width: DS.Layout.ring, height: DS.Layout.ring)
        .animation(DS.Motion.progress(reduceMotion: reduceMotion), value: clamped)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("Tiến độ")
        .accessibilityValue(Text(clamped, format: .percent.precision(.fractionLength(0))))
    }
}

// MARK: - Feedback

/// Floating capsule message with an optional action (e.g. "Hoàn tác"). Overlay surface.
struct DSToast: View {
    let message: String
    var systemImage: String? = nil
    var actionTitle: String? = nil
    var actionSystemImage: String = "arrow.uturn.backward"
    var action: (() -> Void)? = nil

    var body: some View {
        HStack(spacing: DS.Layout.gap) {
            if let systemImage {
                Image(systemName: systemImage)
                    .font(DS.Typography.callout)
                    .foregroundStyle(DS.Colors.icon)
                    .accessibilityHidden(true)
            }
            Text(message)
                .font(DS.Typography.callout)
                .foregroundStyle(DS.Colors.text)
                .lineLimit(1)
            if let actionTitle, let action {
                Button(action: action) {
                    Label(actionTitle, systemImage: actionSystemImage)
                }
                .buttonStyle(DSGhostButtonStyle())
            }
        }
        .padding(.leading, DS.Layout.screenPad)
        .padding(.trailing, actionTitle == nil ? DS.Layout.screenPad : DS.Layout.tight)
        .frame(minHeight: DS.Layout.toast)
        .dsOverlaySurface(in: Capsule())
        .accessibilityElement(children: .contain)
    }
}

/// Empty list: `icon`-tone glyph in a `hover` circle, headline, secondary body, optional
/// primary action. No colour tints — except `celebrate` ("everything is done"), which
/// swaps the icon for the lime brand mark.
struct DSEmptyState: View {
    let systemImage: String
    var celebrate: Bool = false
    let title: String
    let message: String
    var actionTitle: String? = nil
    var actionSystemImage: String = "plus"
    var action: (() -> Void)? = nil

    var body: some View {
        VStack(spacing: DS.Layout.stack) {
            Group {
                if celebrate {
                    DSBrandMark(size: DS.Layout.emptyIcon, identity: true)
                } else {
                    Image(systemName: systemImage)
                        .font(.title3)
                        .foregroundStyle(DS.Colors.icon)
                        .frame(width: DS.Layout.emptyIcon, height: DS.Layout.emptyIcon)
                        .background(Circle().fill(DS.Colors.hover))
                }
            }
            .padding(.bottom, DS.Layout.stack)
            .accessibilityHidden(true)
            Text(title)
                .font(DS.Typography.headline)
                .foregroundStyle(DS.Colors.text)
            Text(message)
                .font(DS.Typography.callout)
                .foregroundStyle(DS.Colors.textSecondary)
                .multilineTextAlignment(.center)
            if let actionTitle, let action {
                Button(action: action) {
                    Label(actionTitle, systemImage: actionSystemImage)
                }
                .buttonStyle(DSPrimaryButtonStyle())
                .padding(.top, DS.Layout.stack)
            }
        }
        .frame(maxWidth: .infinity)
        .padding(.vertical, DS.Layout.sectionGap * 2)
    }
}
