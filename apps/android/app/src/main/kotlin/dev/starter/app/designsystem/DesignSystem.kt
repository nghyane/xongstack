package dev.starter.app.designsystem

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.starter.app.R

/** Design tokens mirrored from `design/tokens.json`. Change tokens there first. */
@Immutable
data class AppColors(
    val background: Color,
    val surface: Color,
    val surfaceHover: Color,
    val border: Color,
    val borderStrong: Color,
    val textPrimary: Color,
    val textSecondary: Color,
    val textTertiary: Color,
    val accent: Color,
    val accentSoft: Color,
    val onAccent: Color,
    val success: Color,
    val danger: Color,
    val star: Color,
)

val LightColors = AppColors(
    background = Color(0xFFF7F7F8), surface = Color(0xFFFFFFFF), surfaceHover = Color(0xFFF7F7FA),
    border = Color(0xFFE6E6EB), borderStrong = Color(0xFFD4D4DB),
    textPrimary = Color(0xFF17171C), textSecondary = Color(0xFF62626E), textTertiary = Color(0xFF9C9CA8),
    accent = Color(0xFF5B5BD6), accentSoft = Color(0xFFEDEDFC), onAccent = Color.White,
    success = Color(0xFF2F9E6E), danger = Color(0xFFE5484D), star = Color(0xFFF5A524),
)

val DarkColors = AppColors(
    background = Color(0xFF0F0F12), surface = Color(0xFF19191E), surfaceHover = Color(0xFF202027),
    border = Color(0xFF27272E), borderStrong = Color(0xFF36363F),
    textPrimary = Color(0xFFEDEDF2), textSecondary = Color(0xFFA3A3AF), textTertiary = Color(0xFF6C6C78),
    accent = Color(0xFF7B7BF0), accentSoft = Color(0xFF23233D), onAccent = Color.White,
    success = Color(0xFF3DBF85), danger = Color(0xFFF2555A), star = Color(0xFFF7B547),
)

/** Inter (SIL OFL), bundled in res/font. */
val Inter = FontFamily(
    Font(R.font.inter_regular, FontWeight.Normal),
    Font(R.font.inter_medium, FontWeight.Medium),
    Font(R.font.inter_semibold, FontWeight.SemiBold),
    Font(R.font.inter_bold, FontWeight.Bold),
)

/** Type scale (`type` in tokens.json). */
@Immutable
data class AppType(
    val display: TextStyle = TextStyle(fontFamily = Inter, fontSize = 28.sp, lineHeight = 34.sp, fontWeight = FontWeight.Bold, letterSpacing = (-0.6).sp),
    val title: TextStyle = TextStyle(fontFamily = Inter, fontSize = 17.sp, lineHeight = 24.sp, fontWeight = FontWeight.SemiBold, letterSpacing = (-0.2).sp),
    val body: TextStyle = TextStyle(fontFamily = Inter, fontSize = 15.sp, lineHeight = 22.sp, fontWeight = FontWeight.Normal, letterSpacing = (-0.1).sp),
    val callout: TextStyle = TextStyle(fontFamily = Inter, fontSize = 13.sp, lineHeight = 18.sp, fontWeight = FontWeight.Medium),
    val caption: TextStyle = TextStyle(fontFamily = Inter, fontSize = 12.sp, lineHeight = 16.sp, fontWeight = FontWeight.Normal),
    val overline: TextStyle = TextStyle(fontFamily = Inter, fontSize = 11.sp, lineHeight = 16.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 0.6.sp),
)

object AppRadius {
    val sm = 6.dp
    val md = 10.dp
    val lg = 14.dp
}

private val LocalAppColors = staticCompositionLocalOf { LightColors }
private val LocalAppType = staticCompositionLocalOf { AppType() }

object AppTheme {
    val colors: AppColors @Composable get() = LocalAppColors.current
    val type: AppType @Composable get() = LocalAppType.current
}

@Composable
fun AppTheme(darkTheme: Boolean = isSystemInDarkTheme(), content: @Composable () -> Unit) {
    val colors = if (darkTheme) DarkColors else LightColors
    val type = AppType()
    // Map tokens onto Material 3 so stock components (TextField, ripple, dialogs) match.
    val scheme = (if (darkTheme) darkColorScheme() else lightColorScheme()).copy(
        primary = colors.accent, onPrimary = colors.onAccent, primaryContainer = colors.accentSoft,
        background = colors.background, onBackground = colors.textPrimary,
        surface = colors.surface, onSurface = colors.textPrimary, onSurfaceVariant = colors.textSecondary,
        outline = colors.border, outlineVariant = colors.border, error = colors.danger,
    )
    val material = Typography().let { base ->
        Typography(
            displaySmall = type.display, titleMedium = type.title, bodyLarge = type.body, bodyMedium = type.body,
            labelLarge = type.callout, labelMedium = type.callout, bodySmall = type.caption, labelSmall = type.overline,
            titleLarge = base.titleLarge.copy(fontFamily = Inter), headlineSmall = base.headlineSmall.copy(fontFamily = Inter),
        )
    }
    CompositionLocalProvider(LocalAppColors provides colors, LocalAppType provides type) {
        MaterialTheme(colorScheme = scheme, typography = material, content = content)
    }
}
