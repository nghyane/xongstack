package dev.starter.app.designsystem

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.draw.innerShadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpOffset
import androidx.compose.ui.unit.dp

/*
 * Depth ("tactile" surfaces) from tokens.json → elevation. Uses Compose 1.9
 * dropShadow / innerShadow so every token layer (offset, blur, spread, inset) maps 1:1.
 * Use `raised` for cards, inputs and chips; `floating` only above content (toast).
 * Do not stack depth on every element: rows inside a raised card stay flat.
 */

private fun Modifier.layers(shape: Shape, layers: List<ShadowLayer>, inset: Boolean): Modifier =
    layers.filter { it.inset == inset }.fold(this) { acc, l ->
        val shadow = Shadow(
            radius = l.blur.dp,
            spread = l.spread.dp,
            offset = DpOffset(l.x.dp, l.y.dp),
            color = l.color.copy(alpha = l.alpha),
        )
        if (inset) acc.innerShadow(shape, shadow) else acc.dropShadow(shape, shadow)
    }

fun Modifier.raised(shape: Shape): Modifier = composed {
    val c = AppTheme.colors
    val e = AppTheme.elevation
    this
        .layers(shape, e.raised, inset = false)
        .clip(shape)
        .background(Brush.verticalGradient(listOf(c.elevTop, c.elevBottom)))
        // No stroke: the edge is light — inner rim (top) + inner shade (bottom) from tokens.
        .layers(shape, e.raised, inset = true)
}

fun Modifier.floating(shape: Shape, background: Color): Modifier = composed {
    val c = AppTheme.colors
    val e = AppTheme.elevation
    this
        .layers(shape, e.floating, inset = false)
        .clip(shape)
        .background(background)
        .layers(shape, e.floating, inset = true)
}

/**
 * Primary action. Enabled: lit accent gradient, inner rim/shade, soft colored glow.
 * Disabled: recessed into the surface (well) — never the enabled style at low alpha.
 */
fun Modifier.accentRaised(shape: Shape, enabled: Boolean = true): Modifier = composed {
    val c = AppTheme.colors
    if (!enabled) {
        this.clip(shape).background(c.recessed).well(shape)
    } else {
        this
            .dropShadow(shape, Shadow(radius = 14.dp, spread = (-4).dp, offset = DpOffset(0.dp, 4.dp), color = c.glow.copy(alpha = 0.35f)))
            .clip(shape)
            .background(Brush.verticalGradient(listOf(c.accentTop, c.accentBottom)))
            .innerShadow(shape, Shadow(radius = 0.dp, offset = DpOffset(0.dp, 1.dp), color = Color.White.copy(alpha = 0.28f)))
            .innerShadow(shape, Shadow(radius = 0.dp, offset = DpOffset(0.dp, (-1).dp), color = Color.Black.copy(alpha = 0.22f)))
    }
}

/** Ambient light behind the screen so depth reads (docs/LESSONS.md F1). */
@Composable
fun Backdrop(modifier: Modifier = Modifier) {
    val c = AppTheme.colors
    val a = AppTheme.elevation.glowAlpha
    Box(
        modifier
            .fillMaxSize()
            .background(c.background)
            .background(Brush.radialGradient(listOf(c.glow.copy(alpha = a), Color.Transparent), center = androidx.compose.ui.geometry.Offset(0f, 0f), radius = 1100f))
            .background(Brush.verticalGradient(0f to c.glow.copy(alpha = a * 0.45f), 0.45f to Color.Transparent)),
    )
}

/** Recessed track (inner shadows): chip track, checkbox, progress track. */
fun Modifier.well(shape: Shape): Modifier = composed {
    this.clip(shape).layers(shape, AppTheme.elevation.well, inset = true)
}

/** Focus is a soft outer glow only; nothing changes the edge (docs/LESSONS.md G). */
fun Modifier.focusRing(shape: Shape, color: Color, visible: Boolean): Modifier = composed {
    if (!visible) {
        this
    } else {
        // Soft glow, not a crisp ring (a sharp ring reads as a recolored border).
        val e = AppTheme.elevation
        this.dropShadow(shape, Shadow(radius = e.focusGlowBlur.dp, spread = 1.dp, color = color.copy(alpha = e.focusRingAlpha)))
    }
}

/**
 * Etched divider: dark line over a light line. `inset` aligns it with the text column
 * (item separators) or the card padding (section separators). Never edge to edge.
 */
@Composable
fun EtchedDivider(inset: Dp, modifier: Modifier = Modifier) {
    val e = AppTheme.elevation
    Column(modifier.fillMaxWidth().padding(start = inset)) {
        Box(Modifier.fillMaxWidth().height(1.dp).background(e.dividerDark))
        Box(Modifier.fillMaxWidth().height(1.dp).background(e.dividerLight))
    }
}
