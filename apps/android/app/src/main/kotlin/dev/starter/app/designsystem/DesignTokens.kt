// Design tokens. The same names and values live in crates/ui/src/tokens.rs and
// apps/ios/.../DesignTokens.swift: change all three together. Meaning: docs/DESIGN.md.
package dev.starter.app.designsystem

import androidx.compose.runtime.Immutable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** Colour roles; same roles in every theme (docs/DESIGN.md). */
@Immutable
data class AppColors(
    val canvas: Color,
    val surface: Color,
    val raised: Color,
    val hover: Color,
    val canvasHover: Color,
    val selected: Color,
    val border: Color,
    val text: Color,
    val textSecondary: Color,
    val textTertiary: Color,
    val icon: Color,
    val control: Color,
    val accent: Color,
    val accentText: Color,
    val onAccent: Color,
    val focusRing: Color,
    val star: Color,
    val danger: Color,
    val scrim: Color,
    val brand: Color,
    val onBrand: Color,
    val done: Color,
    val onDone: Color,
    val starFill: Color,
    val dangerFill: Color,
    val onFill: Color,
)

val LightColors = AppColors(
    canvas = Color(0xFFF7F7F8),
    surface = Color(0xFFFFFFFF),
    raised = Color(0xFFFFFFFF),
    hover = Color(0xFFF4F4F5),
    canvasHover = Color(0xFFEDEDEF),
    selected = Color(0xFFEDEDEF),
    border = Color(0xFFE7E7EA),
    text = Color(0xFF18181B),
    textSecondary = Color(0xFF6B6B74),
    textTertiary = Color(0xFF8E8E97),
    icon = Color(0xFF71717A),
    control = Color(0xFF82828B),
    accent = Color(0xFF18181B),
    accentText = Color(0xFF18181B),
    onAccent = Color(0xFFFFFFFF),
    focusRing = Color(0x1F18181B),
    star = Color(0xFFB47200),
    danger = Color(0xFFD1343F),
    scrim = Color(0x3318181B),
    brand = Color(0xFF2C7A5A),
    onBrand = Color(0xFFFFFFFF),
    done = Color(0xFF2C7A5A),
    onDone = Color(0xFFFFFFFF),
    starFill = Color(0xFFA35F00),
    dangerFill = Color(0xFFC42B36),
    onFill = Color(0xFFFFFFFF),
)

val DarkColors = AppColors(
    canvas = Color(0xFF09090B),
    surface = Color(0xFF111113),
    raised = Color(0xFF19191C),
    hover = Color(0xFF1B1B1E),
    canvasHover = Color(0xFF151517),
    selected = Color(0xFF232327),
    border = Color(0xFF232327),
    text = Color(0xFFEDEDEF),
    textSecondary = Color(0xFFA1A1AA),
    textTertiary = Color(0xFF71717A),
    icon = Color(0xFF8B8B94),
    control = Color(0xFF71717A),
    accent = Color(0xFFEDEDEF),
    accentText = Color(0xFFEDEDEF),
    onAccent = Color(0xFF111113),
    focusRing = Color(0x1FEDEDEF),
    star = Color(0xFFF2B33D),
    danger = Color(0xFFFF6B6B),
    scrim = Color(0x99000000),
    brand = Color(0xFF2C7A5A),
    onBrand = Color(0xFFFFFFFF),
    done = Color(0xFF4FAE86),
    onDone = Color(0xFF0B1A12),
    starFill = Color(0xFFA35F00),
    dangerFill = Color(0xFFC42B36),
    onFill = Color(0xFFFFFFFF),
)

/** Type roles without a font family (AppTheme adds Be Vietnam Pro). */
object AppTypescale {
    val display = TextStyle(fontSize = 28.sp, lineHeight = 34.sp, fontWeight = FontWeight(600))
    val headline = TextStyle(fontSize = 17.sp, lineHeight = 24.sp, fontWeight = FontWeight(600))
    val body = TextStyle(fontSize = 15.sp, lineHeight = 22.sp, fontWeight = FontWeight(400))
    val callout = TextStyle(fontSize = 14.sp, lineHeight = 20.sp, fontWeight = FontWeight(400))
    val calloutStrong = TextStyle(fontSize = 14.sp, lineHeight = 20.sp, fontWeight = FontWeight(500))
    val caption = TextStyle(fontSize = 12.sp, lineHeight = 16.sp, fontWeight = FontWeight(400))
    val captionStrong = TextStyle(fontSize = 12.sp, lineHeight = 16.sp, fontWeight = FontWeight(500))
}

object AppMotion {
    const val FAST = 120
    const val BASE = 200
    const val SLOW = 320
}

object AppRadius {
    val xs = 6.dp
    val sm = 8.dp
    val md = 10.dp
    val lg = 16.dp
    val full = 999.dp
}

/** Icon size and stroke (dp); the icons: res/drawable/ic_*. */
object AppIconSpec {
    val size = 16.dp
    val stroke = 1.5.dp
    val checkSize = 12.dp
    val checkStroke = 1.75.dp
}

/** Keylines and sizes. Text keyline = rowPad + leading + gap. */
object AppLayout {
    val windowGap = 8.dp
    val minWidth = 640.dp
    val minHeight = 520.dp
    val compactBreak = 860.dp
    val sidebar = 232.dp
    val sidebarCompact = 60.dp
    val sidebarPad = 12.dp
    val navRow = 32.dp
    val contentMax = 680.dp
    val contentPad = 40.dp
    val contentPadCompact = 20.dp
    val headerTop = 56.dp
    val sectionGap = 24.dp
    val row = 44.dp
    val groupRow = 36.dp
    val rowPad = 10.dp
    val leading = 20.dp
    val gap = 12.dp
    val tight = 4.dp
    val stack = 8.dp
    val control = 28.dp
    val button = 32.dp
    val buttonSm = 28.dp
    val kbd = 20.dp
    val checkbox = 20.dp
    val icon = 16.dp
    val iconSm = 14.dp
    val ring = 16.dp
    val emptyIcon = 52.dp
    val composer = 52.dp
    val dockBottom = 20.dp
    val toast = 44.dp
    val palette = 600.dp
    val paletteTop = 120.dp
    val paletteInput = 52.dp
    val paletteRow = 40.dp
    val paletteMaxRows = 8.dp
    val toolbar = 56.dp
    val pageTop = 24.dp
    val chip = 32.dp
    val headerGap = 20.dp
    val search = 240.dp
}
