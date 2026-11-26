package dev.starter.app.designsystem

import android.provider.Settings
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.Easing
import androidx.compose.animation.core.FiniteAnimationSpec
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.calculateEndPadding
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilledIconButton
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MenuDefaults
import androidx.compose.material3.Shapes
import androidx.compose.material3.Snackbar
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpOffset
import androidx.compose.ui.unit.dp
import dev.starter.app.R

/*
 * The Compose side of docs/DESIGN.md. Colours, type roles, radii, layout and durations
 * are generated into DesignTokens.kt from design/tokens.json (never edit it); this file
 * adds Be Vietnam Pro, the Material 3 mapping, motion curves and the components screens compose.
 * Like crates/ui, components take meaning (checked, focused, error, selected) — never
 * colours — so a new look is a token change, not a screen change.
 */

// ---------------------------------------------------------------------------------------
// Type
// ---------------------------------------------------------------------------------------

/** Be Vietnam Pro (SIL OFL), the brand face, bundled in res/font; designed for Vietnamese. */
val BeVietnamPro = FontFamily(
    Font(R.font.be_vietnam_pro_regular, FontWeight.Normal),
    Font(R.font.be_vietnam_pro_medium, FontWeight.Medium),
    Font(R.font.be_vietnam_pro_semibold, FontWeight.SemiBold),
    Font(R.font.be_vietnam_pro_bold, FontWeight.Bold),
)

/** The seven type roles of tokens.json (`AppTypescale`) in a font family. */
@Immutable
data class AppType(
    val display: TextStyle,
    val headline: TextStyle,
    val body: TextStyle,
    val callout: TextStyle,
    val calloutStrong: TextStyle,
    val caption: TextStyle,
    val captionStrong: TextStyle,
) {
    companion object {
        fun of(family: FontFamily) = AppType(
            display = AppTypescale.display.copy(fontFamily = family),
            headline = AppTypescale.headline.copy(fontFamily = family),
            body = AppTypescale.body.copy(fontFamily = family),
            callout = AppTypescale.callout.copy(fontFamily = family),
            calloutStrong = AppTypescale.calloutStrong.copy(fontFamily = family),
            caption = AppTypescale.caption.copy(fontFamily = family),
            captionStrong = AppTypescale.captionStrong.copy(fontFamily = family),
        )
    }
}

// ---------------------------------------------------------------------------------------
// Motion (tokens.json `motion`; the generator emits durations only)
// ---------------------------------------------------------------------------------------

object AppEasing {
    /** Layout changes, colour fades, exits. */
    val Standard: Easing = CubicBezierEasing(0.2f, 0f, 0f, 1f)
    /** Things arriving (rows, toasts, errors). */
    val Decelerate: Easing = CubicBezierEasing(0.05f, 0.7f, 0.1f, 1f)
}

object AppSpring {
    const val STIFFNESS = 380f
    const val DAMPING = 0.8f
}

/** tokens.json `motion.reduced`: transforms and height become a 100ms opacity fade. */
const val REDUCED_FADE_MILLIS = 100

/** A token-duration tween; under reduced motion the 100ms fade. */
fun <T> appTween(durationMillis: Int, reduce: Boolean, easing: Easing = AppEasing.Standard): FiniteAnimationSpec<T> =
    tween(if (reduce) REDUCED_FADE_MILLIS else durationMillis, easing = easing)

/** The "pop" spring (checkbox tick, star); reduced motion has no scale, so it snaps. */
fun <T> appSpring(reduce: Boolean): FiniteAnimationSpec<T> =
    if (reduce) snap() else spring(dampingRatio = AppSpring.DAMPING, stiffness = AppSpring.STIFFNESS)

// ---------------------------------------------------------------------------------------
// Touch keylines (DESIGN.md "Keyline" with the leading column widened to a touch target)
// ---------------------------------------------------------------------------------------

/**
 * Mobile version of the desktop `line()`: |4 gutter|48 target|4|text… Every row, the group
 * header, the composer and the empty state's action line their text up on [text].
 */
object TouchLayout {
    /** Row gutter inside the panel. */
    val rowInset = AppLayout.tight
    /** Minimum touch target (spec: ≥ 44dp). */
    val target = 48.dp
    val gap = AppLayout.tight
    /** Text keyline from the panel edge (56). */
    val text = rowInset + target + gap
    /** Centre of the leading column (checkbox, `+`, chevron) from the panel edge (28). */
    val leadingCenter = rowInset + target / 2
    /** Minimum row height. */
    val row = 56.dp
    /** Horizontal page margin (large title, subtitle, chips). */
    val page = 16.dp
}

// ---------------------------------------------------------------------------------------
// Theme
// ---------------------------------------------------------------------------------------

private val LocalAppColors = staticCompositionLocalOf { LightColors }
private val LocalAppType = staticCompositionLocalOf { AppType.of(FontFamily.Default) }
private val LocalReduceMotion = staticCompositionLocalOf { false }

object AppTheme {
    val colors: AppColors @Composable @ReadOnlyComposable get() = LocalAppColors.current
    val type: AppType @Composable @ReadOnlyComposable get() = LocalAppType.current

    /** True when the user turned animations off (animator duration scale = 0). */
    val reduceMotion: Boolean @Composable @ReadOnlyComposable get() = LocalReduceMotion.current
}

/**
 * Light or dark from the same roles, following the system. Also maps the roles onto
 * Material 3 so stock components (ripples, menus, snackbars, selection) match.
 */
@Composable
fun AppTheme(darkTheme: Boolean = isSystemInDarkTheme(), content: @Composable () -> Unit) {
    val colors = if (darkTheme) DarkColors else LightColors
    val type = remember { AppType.of(BeVietnamPro) }
    val context = LocalContext.current
    val reduceMotion = remember(context) {
        Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f
    }
    val scheme = remember(colors, darkTheme) { colors.toColorScheme(darkTheme) }
    val typography = remember(type) { type.toTypography() }
    CompositionLocalProvider(
        LocalAppColors provides colors,
        LocalAppType provides type,
        LocalReduceMotion provides reduceMotion,
    ) {
        MaterialTheme(colorScheme = scheme, typography = typography, shapes = AppShapes, content = content)
    }
}

private fun AppColors.toColorScheme(dark: Boolean): ColorScheme =
    (if (dark) darkColorScheme() else lightColorScheme()).copy(
        primary = accent,
        onPrimary = onAccent,
        primaryContainer = selected,
        onPrimaryContainer = text,
        inversePrimary = onAccent,
        secondary = accent,
        onSecondary = onAccent,
        secondaryContainer = selected,
        onSecondaryContainer = text,
        tertiary = star,
        onTertiary = onAccent,
        background = canvas,
        onBackground = text,
        surface = surface,
        onSurface = text,
        surfaceVariant = hover,
        onSurfaceVariant = textSecondary,
        // No tonal-elevation tint: depth comes from the roles (DESIGN.md "Chiều sâu").
        surfaceTint = Color.Transparent,
        inverseSurface = text,
        inverseOnSurface = surface,
        error = danger,
        onError = onAccent,
        outline = border,
        outlineVariant = border,
        scrim = scrim,
        surfaceBright = raised,
        surfaceDim = canvas,
        surfaceContainerLowest = surface,
        surfaceContainerLow = surface,
        surfaceContainer = raised,
        surfaceContainerHigh = raised,
        surfaceContainerHighest = hover,
    )

private fun AppType.toTypography(): Typography {
    val base = Typography()
    val family = body.fontFamily
    return Typography(
        displayLarge = base.displayLarge.copy(fontFamily = family),
        displayMedium = base.displayMedium.copy(fontFamily = family),
        displaySmall = display,
        // LargeTopAppBar: expanded title = headlineMedium, collapsed = titleLarge.
        headlineLarge = display,
        headlineMedium = display,
        headlineSmall = display,
        titleLarge = headline,
        titleMedium = body.copy(fontWeight = FontWeight.Medium),
        titleSmall = calloutStrong,
        bodyLarge = body,
        bodyMedium = callout,
        bodySmall = caption,
        labelLarge = calloutStrong,
        labelMedium = captionStrong,
        labelSmall = caption,
    )
}

private val AppShapes = Shapes(
    extraSmall = RoundedCornerShape(AppRadius.xs),
    small = RoundedCornerShape(AppRadius.sm),
    medium = RoundedCornerShape(AppRadius.md),
    large = RoundedCornerShape(AppRadius.lg),
    extraLarge = RoundedCornerShape(AppRadius.lg),
)

// ---------------------------------------------------------------------------------------
// Icons: the xong icon set (res/drawable/ic_*.xml, generated by scripts/gen-icons.py from
// design/icons — the same Lucide subset and stroke on every platform)
// ---------------------------------------------------------------------------------------

/**
 * One icon of the xong set. The stroke is baked into the vector for [AppIconSpec.size]
 * (1.5dp at 16dp), so keep the default size unless the spec says otherwise (the checkbox
 * check, the brand mark). [tint] defaults to the surrounding content colour (buttons,
 * menu items, app bar actions set it).
 */
@Composable
fun AppIcon(
    name: Int,
    contentDescription: String?,
    modifier: Modifier = Modifier,
    tint: Color = LocalContentColor.current,
    size: Dp = AppIconSpec.size,
) {
    Icon(painterResource(name), contentDescription = contentDescription, modifier = modifier.size(size), tint = tint)
}

// ---------------------------------------------------------------------------------------
// Components
// ---------------------------------------------------------------------------------------

/**
 * Round checkbox (20dp) with a 48dp target. Open: 1.5dp ring in `control`. Done: `done` fill +
 * check in `onDone` — the ticked box is the brand mark. The fill fades (base, standard)
 * and the check pops (spring). Reduced motion: fades only.
 */
@Composable
fun RoundCheckbox(
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
    contentDescription: String,
    modifier: Modifier = Modifier,
) {
    val c = AppTheme.colors
    val reduce = AppTheme.reduceMotion
    val fill by animateColorAsState(
        if (checked) c.done else c.done.copy(alpha = 0f),
        appTween(AppMotion.BASE, reduce),
        label = "checkbox-fill",
    )
    val ring by animateColorAsState(if (checked) c.done else c.control, appTween(AppMotion.BASE, reduce), label = "checkbox-ring")
    val checkScale by animateFloatAsState(if (checked) 1f else 0.4f, appSpring(reduce), label = "checkbox-pop")
    val checkAlpha by animateFloatAsState(if (checked) 1f else 0f, appTween(AppMotion.FAST, reduce), label = "checkbox-check")
    Box(
        modifier
            .size(TouchLayout.target)
            .clip(CircleShape)
            .toggleable(value = checked, role = Role.Checkbox, onValueChange = onCheckedChange)
            .semantics { this.contentDescription = contentDescription },
        contentAlignment = Alignment.Center,
    ) {
        Box(
            Modifier
                .size(AppLayout.checkbox)
                .background(fill, CircleShape)
                .border(AppIconSpec.stroke, ring, CircleShape),
            contentAlignment = Alignment.Center,
        ) {
            // check_bold at checkSize: 1.75dp, a touch heavier than the 1.5dp ring.
            AppIcon(
                R.drawable.ic_check_bold,
                contentDescription = null,
                tint = c.onDone,
                size = AppIconSpec.checkSize,
                modifier = Modifier.graphicsLayer {
                    scaleX = checkScale
                    scaleY = checkScale
                    alpha = checkAlpha
                },
            )
        }
    }
}

/** The one main action of a view: `accent` fill, `onAccent` label. */
@Composable
fun PrimaryButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    icon: Int? = null,
    enabled: Boolean = true,
) {
    val c = AppTheme.colors
    Button(
        onClick = onClick,
        modifier = modifier.heightIn(min = 40.dp),
        enabled = enabled,
        shape = RoundedCornerShape(AppRadius.md),
        colors = ButtonDefaults.buttonColors(
            containerColor = c.accent,
            contentColor = c.onAccent,
            disabledContainerColor = c.hover,
            disabledContentColor = c.textTertiary,
        ),
        contentPadding = PaddingValues(horizontal = 16.dp),
    ) {
        if (icon != null) {
            AppIcon(icon, contentDescription = null)
            Spacer(Modifier.width(AppLayout.stack))
        }
        Text(text, style = AppTheme.type.calloutStrong)
    }
}

/** Quiet action next to content (group header, toast): text only, `textSecondary`. */
@Composable
fun GhostButton(text: String, onClick: () -> Unit, modifier: Modifier = Modifier) {
    TextButton(
        onClick = onClick,
        modifier = modifier,
        shape = RoundedCornerShape(AppRadius.md),
        colors = ButtonDefaults.textButtonColors(contentColor = AppTheme.colors.textSecondary),
    ) {
        Text(text, style = AppTheme.type.calloutStrong)
    }
}

/**
 * The composer: a floating pill docked at the bottom. `raised` fill, 1dp `border` stroke
 * and a soft shadow; focus turns the stroke `control`, an error turns it `danger` and shows
 * the message above the pill. `+` in the leading column; when there is text, a round
 * primary send button. IME Done submits and keeps focus, so the next task can follow.
 */
@Composable
fun ComposerField(
    value: String,
    onValueChange: (String) -> Unit,
    onSubmit: () -> Unit,
    placeholder: String,
    modifier: Modifier = Modifier,
    error: String? = null,
    submitLabel: String = "Thêm",
    focusRequester: FocusRequester = remember { FocusRequester() },
) {
    val c = AppTheme.colors
    val t = AppTheme.type
    val reduce = AppTheme.reduceMotion
    var focused by remember { mutableStateOf(false) }
    val stroke by animateColorAsState(
        when {
            error != null -> c.danger
            focused -> c.control
            else -> c.border
        },
        appTween(AppMotion.FAST, reduce),
        label = "composer-stroke",
    )
    Column(modifier) {
        // Error above the pill, on the text keyline.
        FieldError(error, Modifier.padding(start = TouchLayout.text - TouchLayout.rowInset, bottom = AppLayout.stack))
        Row(
            Modifier
                .fillMaxWidth()
                .heightIn(min = AppLayout.composer)
                .shadow(6.dp, CircleShape, clip = false)
                .background(c.raised, CircleShape)
                .border(1.dp, stroke, CircleShape)
                .padding(end = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(Modifier.width(TouchLayout.target), contentAlignment = Alignment.Center) {
                AppIcon(R.drawable.ic_plus, contentDescription = null, tint = c.icon)
            }
            Spacer(Modifier.width(TouchLayout.gap))
            BasicTextField(
                value = value,
                onValueChange = onValueChange,
                modifier = Modifier
                    .weight(1f)
                    .focusRequester(focusRequester)
                    .onFocusChanged { focused = it.isFocused }
                    .semantics { contentDescription = placeholder },
                textStyle = t.body.copy(color = c.text),
                cursorBrush = SolidColor(c.accent),
                singleLine = true,
                keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences, imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(onDone = { onSubmit() }),
                decorationBox = { inner ->
                    Box(contentAlignment = Alignment.CenterStart) {
                        if (value.isEmpty()) {
                            Text(placeholder, style = t.body, color = c.textTertiary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                        inner()
                    }
                },
            )
            AnimatedVisibility(
                visible = value.isNotBlank(),
                enter = if (reduce) fadeIn(tween(REDUCED_FADE_MILLIS)) else fadeIn(tween(AppMotion.FAST)) + scaleIn(appSpring(false), initialScale = 0.6f),
                exit = fadeOut(tween(if (reduce) REDUCED_FADE_MILLIS else AppMotion.FAST)),
            ) {
                FilledIconButton(
                    onClick = onSubmit,
                    modifier = Modifier.size(36.dp),
                    shape = CircleShape,
                    colors = IconButtonDefaults.filledIconButtonColors(containerColor = c.accent, contentColor = c.onAccent),
                ) {
                    AppIcon(R.drawable.ic_arrow_up, contentDescription = submitLabel)
                }
            }
        }
    }
}

/**
 * Text field inside a row (renaming): just the text, the row draws the frame. Takes focus
 * when it appears, cursor at the end. [onFocusLost] fires when focus leaves after it was
 * focused (not on the initial unfocused callback).
 */
@Composable
fun InlineTextField(
    value: String,
    onValueChange: (String) -> Unit,
    onDone: () -> Unit,
    onFocusLost: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val c = AppTheme.colors
    val focusRequester = remember { FocusRequester() }
    var field by remember { mutableStateOf(TextFieldValue(value, TextRange(value.length))) }
    var hadFocus by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) { focusRequester.requestFocus() }
    BasicTextField(
        // The presenter owns the text; the local value only adds selection/composition.
        value = if (field.text == value) field else TextFieldValue(value, TextRange(value.length)),
        onValueChange = {
            field = it
            if (it.text != value) onValueChange(it.text)
        },
        modifier = modifier
            .focusRequester(focusRequester)
            .onFocusChanged {
                if (it.isFocused) {
                    hadFocus = true
                } else if (hadFocus) {
                    hadFocus = false
                    onFocusLost()
                }
            },
        textStyle = AppTheme.type.body.copy(color = c.text),
        cursorBrush = SolidColor(c.accent),
        singleLine = true,
        keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences, imeAction = ImeAction.Done),
        keyboardActions = KeyboardActions(onDone = { onDone() }),
    )
}

/** Validation message in `danger`, announced politely; keeps its text while fading out. */
@Composable
fun FieldError(message: String?, modifier: Modifier = Modifier) {
    val last = remember { LastText() }
    if (message != null) last.text = message
    AnimatedVisibility(
        visible = message != null,
        modifier = modifier,
        enter = fadeIn(tween(AppMotion.FAST, easing = AppEasing.Decelerate)),
        exit = fadeOut(tween(AppMotion.FAST)),
    ) {
        Text(
            last.text,
            style = AppTheme.type.caption,
            color = AppTheme.colors.danger,
            modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
        )
    }
}

private class LastText {
    var text: String = ""
}

/**
 * FilterChip's padding before its leading icon. A chip row starts this much before the page
 * keyline, so the chip *icon* (not the chip fill) lines up with the title, as on iOS and desktop.
 */
val ListChipInset = 8.dp

/**
 * Smart-list chip. Selected: `selected` fill, `text` label and icon. Unselected: no fill,
 * no border, `textSecondary` label, `icon` icon. The count follows the label, only when > 0.
 */
@Composable
fun ListChip(
    label: String,
    count: Int,
    icon: Int,
    selected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val c = AppTheme.colors
    FilterChip(
        selected = selected,
        onClick = onClick,
        modifier = modifier,
        label = {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(label, style = if (selected) AppTheme.type.calloutStrong else AppTheme.type.callout)
                // Zero is noise (docs/DECISIONS.md): the count shows only when there is something.
                if (count > 0) {
                    Text("$count", style = AppTheme.type.caption, color = if (selected) c.textSecondary else c.textTertiary)
                }
            }
        },
        leadingIcon = { AppIcon(icon, contentDescription = null, tint = if (selected) c.text else c.icon) },
        shape = RoundedCornerShape(AppRadius.full),
        colors = FilterChipDefaults.filterChipColors(
            containerColor = Color.Transparent,
            labelColor = c.textSecondary,
            selectedContainerColor = c.selected,
            selectedLabelColor = c.text,
        ),
        border = null,
    )
}

/**
 * Completion pie (desktop `ProgressRing`): a thin `control` outline with the done share
 * filled in `done` from 12 o'clock, inset from the outline. A pie reads as progress; a
 * bare arc reads as "loading". Tweens (slow, standard) unless motion is reduced.
 */
@Composable
fun ProgressRing(value: Float, modifier: Modifier = Modifier) {
    val c = AppTheme.colors
    val target = value.coerceIn(0f, 1f)
    val shown by animateFloatAsState(
        target,
        if (AppTheme.reduceMotion) snap() else tween(AppMotion.SLOW, easing = AppEasing.Standard),
        label = "progress",
    )
    Canvas(
        modifier
            .size(AppLayout.ring)
            .semantics { progressBarRangeInfo = ProgressBarRangeInfo(target, 0f..1f) },
    ) {
        val stroke = 1.5.dp.toPx()
        val outline = (size.minDimension - stroke) / 2f
        drawCircle(c.control, radius = outline, style = Stroke(width = stroke))
        if (shown <= 0.001f) return@Canvas
        val r = size.minDimension / 2f - stroke - 1.5.dp.toPx()
        if (shown >= 0.999f) {
            drawCircle(c.done, radius = r)
        } else {
            drawArc(
                color = c.done,
                startAngle = -90f,
                sweepAngle = 360f * shown,
                useCenter = true,
                topLeft = Offset(center.x - r, center.y - r),
                size = Size(r * 2f, r * 2f),
            )
        }
    }
}

/**
 * The "done dot": a filled circle with a check at 60% — the completed checkbox, which is
 * the logo. Default follows the theme (`done` / `onDone`); the app icon itself is generated by tools/brand.py.
 */
@Composable
fun BrandMark(size: Dp, modifier: Modifier = Modifier) {
    val c = AppTheme.colors
    Box(
        modifier
            .size(size)
            .background(c.done, CircleShape),
        contentAlignment = Alignment.Center,
    ) {
        // Small marks need the bold check to keep the same visual weight.
        AppIcon(
            if (size < 32.dp) R.drawable.ic_check_bold else R.drawable.ic_check,
            contentDescription = null,
            tint = c.onDone,
            size = size * 0.6f,
        )
    }
}

/**
 * Collapsible group header ("Đã xong · 2") on the text keyline, chevron in the leading
 * column, optional action on the right (it does not toggle the group).
 */
@Composable
fun GroupHeader(
    label: String,
    count: Int,
    open: Boolean,
    onToggle: () -> Unit,
    modifier: Modifier = Modifier,
    action: (@Composable () -> Unit)? = null,
) {
    val c = AppTheme.colors
    Row(
        modifier
            .fillMaxWidth()
            .padding(horizontal = TouchLayout.rowInset)
            .clip(RoundedCornerShape(AppRadius.md))
            .clickable(onClickLabel = if (open) "Thu gọn" else "Mở rộng", role = Role.Button, onClick = onToggle)
            .semantics {
                heading()
                stateDescription = if (open) "Đang mở" else "Đã thu gọn"
            }
            .heightIn(min = TouchLayout.target),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.width(TouchLayout.target), contentAlignment = Alignment.Center) {
            AppIcon(if (open) R.drawable.ic_chevron_down else R.drawable.ic_chevron_right, contentDescription = null, tint = c.icon)
        }
        Spacer(Modifier.width(TouchLayout.gap))
        Text("$label · $count", style = AppTheme.type.captionStrong, color = c.textSecondary, modifier = Modifier.weight(1f))
        if (action != null) {
            // A text action ends where row icons end: an icon sits (target - icon) / 2 inside its
            // 48dp target; TextButton already pads its text by its own content padding.
            val textPad = ButtonDefaults.TextButtonContentPadding.calculateEndPadding(LocalLayoutDirection.current)
            Box(Modifier.padding(end = (TouchLayout.target - AppIconSpec.size) / 2 - textPad)) { action() }
        }
    }
}

/**
 * Empty list: icon in a `hover` circle, headline, secondary body, optional action.
 * [celebrate] swaps the icon for the done dot — the "everything is done" moment.
 */
@Composable
fun EmptyState(
    icon: Int,
    title: String,
    body: String,
    modifier: Modifier = Modifier,
    celebrate: Boolean = false,
    action: (@Composable () -> Unit)? = null,
) {
    val c = AppTheme.colors
    Column(
        modifier
            .fillMaxWidth()
            .padding(horizontal = AppLayout.sectionGap, vertical = AppLayout.sectionGap * 3),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        if (celebrate) {
            BrandMark(AppLayout.emptyIcon)
        } else {
            Box(
                Modifier
                    .size(AppLayout.emptyIcon)
                    .background(c.hover, CircleShape),
                contentAlignment = Alignment.Center,
            ) {
                AppIcon(icon, contentDescription = null, tint = c.icon)
            }
        }
        Spacer(Modifier.height(AppLayout.stack * 2))
        Text(title, style = AppTheme.type.headline, color = c.text, textAlign = TextAlign.Center)
        Spacer(Modifier.height(AppLayout.tight))
        Text(body, style = AppTheme.type.callout, color = c.textSecondary, textAlign = TextAlign.Center)
        if (action != null) {
            Spacer(Modifier.height(AppLayout.sectionGap))
            action()
        }
    }
}

/** Overlay menu (long press, overflow): `raised`, 1dp `border`, shadow, radius lg. */
@Composable
fun AppDropdownMenu(
    expanded: Boolean,
    onDismissRequest: () -> Unit,
    modifier: Modifier = Modifier,
    offset: DpOffset = DpOffset(0.dp, 0.dp),
    content: @Composable ColumnScope.() -> Unit,
) {
    val c = AppTheme.colors
    DropdownMenu(
        expanded = expanded,
        onDismissRequest = onDismissRequest,
        modifier = modifier,
        offset = offset,
        shape = RoundedCornerShape(AppRadius.lg),
        containerColor = c.raised,
        border = BorderStroke(1.dp, c.border),
        content = content,
    )
}

/** Menu entry with a leading icon; `danger` for destructive (undoable) entries. */
@Composable
fun AppMenuItem(
    label: String,
    icon: Int,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    danger: Boolean = false,
    onClick: () -> Unit,
) {
    val c = AppTheme.colors
    DropdownMenuItem(
        text = { Text(label, style = AppTheme.type.callout) },
        onClick = onClick,
        modifier = modifier,
        enabled = enabled,
        leadingIcon = { AppIcon(icon, contentDescription = null) },
        colors = MenuDefaults.itemColors(
            textColor = if (danger) c.danger else c.text,
            leadingIconColor = if (danger) c.danger else c.icon,
            disabledTextColor = c.textTertiary,
            disabledLeadingIconColor = c.textTertiary,
        ),
    )
}

/**
 * Toast as an M3 snackbar: `raised`, 1dp `border`, shadow, radius lg; the action in
 * `text`. Shown above the composer by the Scaffold.
 */
@Composable
fun AppSnackbarHost(hostState: SnackbarHostState, modifier: Modifier = Modifier) {
    val c = AppTheme.colors
    val shape = RoundedCornerShape(AppRadius.lg)
    SnackbarHost(hostState, modifier) { data ->
        val actionLabel = data.visuals.actionLabel
        Snackbar(
            modifier = Modifier
                .padding(horizontal = AppLayout.stack, vertical = AppLayout.tight)
                .border(1.dp, c.border, shape),
            action = actionLabel?.let { label ->
                {
                    TextButton(
                        onClick = { data.performAction() },
                        colors = ButtonDefaults.textButtonColors(contentColor = c.text),
                    ) { Text(label, style = AppTheme.type.calloutStrong) }
                }
            },
            shape = shape,
            containerColor = c.raised,
            contentColor = c.text,
        ) {
            Text(data.visuals.message, style = AppTheme.type.callout, maxLines = 2, overflow = TextOverflow.Ellipsis)
        }
    }
}
