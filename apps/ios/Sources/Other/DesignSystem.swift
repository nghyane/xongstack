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
/// margin, the checkbox column and `gap` put text at 48, while every control keeps a 44pt
/// touch target around its glyph. The composer pill height is the
/// generated `DS.Layout.composer`, the progress ring `DS.Layout.ring`.
extension DS.Layout {
    /// Minimum touch target (HIG).
    static let touchTarget: CGFloat = 44
    /// Leading column: checkbox, group chevron.
    static let mobileLeading: CGFloat = checkbox
    /// Side margin of the screen: the iPhone layout margin, so content lines up with the
    /// navigation large title.
    static let screenPad: CGFloat = 16
    /// Where row text starts, measured from the screen edge.
    static let textKeyline: CGFloat = screenPad + mobileLeading + gap
    /// Room a 44pt hit area needs on each side of a leading-column glyph.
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

// MARK: - Icons

/// The xong icon set (Lucide subset, ISC): one family and one stroke on every platform.
/// Generated by scripts/gen-icons.py into `Resources/Assets.xcassets/Icons` as template
/// SVGs — never edit them. Stroke is 1.5pt at `DS.Icon.size` (16); `checkBold` is drawn
/// for `DS.Icon.checkSize` (12, 1.75pt). Draw them at those sizes so strokes stay equal.
enum DSIconName: String, CaseIterable {
    case inbox, circle, star
    case starFilled = "star-filled"
    case starOff = "star-off"
    case circleCheck = "circle-check"
    case check
    case checkBold = "check-bold"
    case trash, plus, search, moon, sun, monitor
    case sunMoon = "sun-moon"
    case sparkles
    case partyPopper = "party-popper"
    case listTodo = "list-todo"
    case chevronRight = "chevron-right"
    case chevronDown = "chevron-down"
    case arrowUp = "arrow-up"
    case undo2 = "undo-2"
    case pencil, ellipsis, x
}

/// An icon at a fixed size, coloured by `foregroundStyle` (template rendering). Decorative:
/// the control that holds it carries the accessibility label.
struct DSIcon: View {
    let name: DSIconName
    let size: CGFloat

    init(_ name: DSIconName, size: CGFloat = DS.Icon.size) {
        self.name = name
        self.size = size
    }

    var body: some View {
        Self.image(name)
            .resizable()
            .scaledToFit()
            .frame(width: size, height: size)
    }

    /// The bare `Image`, for places that accept nothing else: menu and swipe-action labels
    /// (`Label { Text(…) } icon: { DSIcon.image(.trash) }`). Shown at the asset's 24pt size.
    static func image(_ name: DSIconName) -> Image {
        Image(decorative: name.rawValue).renderingMode(.template)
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

/// Round checkbox (`DS.Layout.checkbox`, 20pt). Open: 1.5pt `control` ring (≥ 3:1). Done:
/// `done` fill + `onDone` check (`check-bold` at `DS.Icon.checkSize`: 1.75pt stroke, never
/// thinner than the ring). The fill fades (standard) and the check pops (spring).
/// Reduce Motion: fade only. Callers give it a 44pt hit area.
struct DSCheckbox: View {
    let isOn: Bool
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        let size = DS.Layout.checkbox
        ZStack {
            Circle()
                .strokeBorder(DS.Colors.control, lineWidth: 1.5)
                .opacity(isOn ? 0 : 1)
            Circle()
                .fill(DS.Colors.done)
                .opacity(isOn ? 1 : 0)
                .animation(DS.Motion.standard(reduceMotion: reduceMotion), value: isOn)
            DSIcon(.checkBold, size: DS.Icon.checkSize)
                .foregroundStyle(DS.Colors.onDone)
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
    let size: CGFloat
    var identity: Bool = false

    var body: some View {
        ZStack {
            Circle().fill(identity ? DS.Colors.brand : DS.Colors.done)
            // Check at 60%: the bold cut keeps small marks legible, the regular one is the
            // app icon's weight.
            DSIcon(size < 32 ? .checkBold : .check, size: size * 0.6)
                .foregroundStyle(identity ? DS.Colors.onBrand : DS.Colors.onDone)
        }
        .frame(width: size, height: size)
        .accessibilityHidden(true)
    }
}

/// Filter chip, monochrome. Selected: `selected` fill, `text` label and icon. Otherwise
/// plain `textSecondary` text with an `icon`-tone glyph, no border. 32pt chip, 44pt hit area.
struct DSChip: View {
    let title: String
    let icon: DSIconName
    var count: Int? = nil
    let isSelected: Bool

    var body: some View {
        HStack(spacing: 6) {
            DSIcon(icon)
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
    var icon: DSIconName? = nil
    var actionTitle: String? = nil
    var actionIcon: DSIconName = .undo2
    var action: (() -> Void)? = nil

    var body: some View {
        HStack(spacing: DS.Layout.gap) {
            if let icon {
                DSIcon(icon)
                    .foregroundStyle(DS.Colors.icon)
            }
            Text(message)
                .font(DS.Typography.callout)
                .foregroundStyle(DS.Colors.text)
                .lineLimit(1)
            if let actionTitle, let action {
                Button(action: action) {
                    Label { Text(actionTitle) } icon: { DSIcon(actionIcon) }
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
    let icon: DSIconName
    var celebrate: Bool = false
    let title: String
    let message: String
    var actionTitle: String? = nil
    var actionIcon: DSIconName = .plus
    var action: (() -> Void)? = nil

    var body: some View {
        VStack(spacing: DS.Layout.stack) {
            Group {
                if celebrate {
                    DSBrandMark(size: DS.Layout.emptyIcon, identity: true)
                } else {
                    DSIcon(icon)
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
                    Label { Text(actionTitle) } icon: { DSIcon(actionIcon) }
                }
                .buttonStyle(DSPrimaryButtonStyle())
                .padding(.top, DS.Layout.stack)
            }
        }
        .frame(maxWidth: .infinity)
        .padding(.vertical, DS.Layout.sectionGap * 2)
    }
}
