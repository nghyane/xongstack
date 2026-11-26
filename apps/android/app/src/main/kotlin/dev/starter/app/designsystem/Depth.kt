package dev.starter.app.designsystem

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.isSystemInDarkTheme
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

/** Primary action: flat accent fill. Disabled keeps the shape and becomes a ghost. */
fun Modifier.primary(shape: Shape, enabled: Boolean = true): Modifier = composed {
    if (enabled) this.clip(shape).background(AppTheme.colors.accentSolid) else this.ghost(shape)
}

/** 1dp hairline divider, inset to the text column (never edge to edge in a surface). */
@Composable
fun HairlineDivider(inset: Dp, modifier: Modifier = Modifier) {
    Box(modifier.fillMaxWidth().padding(start = inset).height(AppSurface.strokeWidth).background(AppTheme.colors.hairline))
}

/** Soft light in the page background (as in the reference). Surfaces stay flat. */
@Composable
fun Backdrop(modifier: Modifier = Modifier) {
    val c = AppTheme.colors
    val a = if (isSystemInDarkTheme()) AppSurface.GLOW_ALPHA_DARK else AppSurface.GLOW_ALPHA_LIGHT
    Box(
        modifier
            .fillMaxSize()
            .background(c.background)
            .background(Brush.verticalGradient(0f to c.glow.copy(alpha = a), 0.5f to Color.Transparent)),
    )
}
