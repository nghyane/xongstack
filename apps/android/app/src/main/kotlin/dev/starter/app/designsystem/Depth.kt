package dev.starter.app.designsystem

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.unit.Dp

/*
 * Surfaces, measured from the reference (tokens.json `surface`):
 *   surface = flat fill + ONE 1dp stroke, lighter at the top, darker at the bottom
 *   ghost   = transparent + uniform 1dp hairline (chips, icon buttons, disabled primary)
 * No drop shadows, no inner shadows, no glow, no gradient fills.
 */

/** Raised surface. `focus` swaps the gradient stroke for a solid color of the same width. */
fun Modifier.surface(shape: Shape, focus: Color? = null): Modifier = composed {
    val c = AppTheme.colors
    this
        .clip(shape)
        .background(c.raisedFill)
        .border(
            AppSurface.strokeWidth,
            focus?.let { SolidColor(it) } ?: Brush.verticalGradient(listOf(c.strokeTop, c.strokeBottom)),
            shape,
        )
}

/** Ghost control: transparent with a uniform 1dp hairline. */
fun Modifier.ghost(shape: Shape): Modifier = composed {
    this.clip(shape).border(AppSurface.strokeWidth, AppTheme.colors.hairline, shape)
}

/**
 * Primary action: cream fill (textPrimary), black label. Disabled keeps the shape and
 * becomes a ghost; it sits on the input surface, so its ring uses strokeTop (the page
 * hairline vanishes on raisedFill).
 */
fun Modifier.primary(shape: Shape, enabled: Boolean = true): Modifier = composed {
    val c = AppTheme.colors
    if (enabled) {
        this.clip(shape).background(c.textPrimary)
    } else {
        this.clip(shape).border(AppSurface.strokeWidth, c.strokeTop, shape)
    }
}

/**
 * 1dp divider inside a surface, inset to the text column. Uses strokeBottom (the
 * surface's darker edge tone): the page hairline is invisible on raisedFill.
 */
@Composable
fun HairlineDivider(inset: Dp, modifier: Modifier = Modifier) {
    Box(modifier.fillMaxWidth().padding(start = inset).height(AppSurface.strokeWidth).background(AppTheme.colors.strokeBottom))
}

/** The reference page: black with a faint neutral sheen at the top. Background only. */
@Composable
fun Backdrop(modifier: Modifier = Modifier) {
    val c = AppTheme.colors
    Box(modifier.fillMaxSize().background(Brush.verticalGradient(0f to c.backdropSheen, 0.4f to c.background)))
}
