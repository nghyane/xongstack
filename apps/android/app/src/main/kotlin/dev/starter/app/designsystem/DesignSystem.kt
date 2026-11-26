package dev.starter.app.designsystem

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import dev.starter.app.R

/** Colors, motion and radii are generated into DesignTokens.kt from design/tokens.json
 * (scripts/gen-tokens.py). This file holds typography and the theme wiring. */

/** Inter (SIL OFL), bundled in res/font. */
val Inter = FontFamily(
    Font(R.font.inter_regular, FontWeight.Normal),
    Font(R.font.inter_medium, FontWeight.Medium),
    Font(R.font.inter_semibold, FontWeight.SemiBold),
    Font(R.font.inter_bold, FontWeight.Bold),
)

/** Playfair Display (SIL OFL), editorial serif for titles; full Vietnamese coverage. */
val Playfair = FontFamily(
    Font(R.font.playfair_regular, FontWeight.Normal),
    Font(R.font.playfair_semibold, FontWeight.SemiBold),
)

/** Type scale (`type` in tokens.json). */
@Immutable
data class AppType(
    val display: TextStyle = TextStyle(fontFamily = Playfair, fontSize = 34.sp, lineHeight = 40.sp, fontWeight = FontWeight.Normal),
    val brand: TextStyle = TextStyle(fontFamily = Playfair, fontSize = 21.sp, lineHeight = 26.sp, fontWeight = FontWeight.SemiBold),
    val title: TextStyle = TextStyle(fontFamily = Inter, fontSize = 17.sp, lineHeight = 24.sp, fontWeight = FontWeight.SemiBold, letterSpacing = (-0.2).sp),
    val body: TextStyle = TextStyle(fontFamily = Inter, fontSize = 15.sp, lineHeight = 22.sp, fontWeight = FontWeight.Normal, letterSpacing = (-0.1).sp),
    val callout: TextStyle = TextStyle(fontFamily = Inter, fontSize = 13.sp, lineHeight = 18.sp, fontWeight = FontWeight.Medium),
    val caption: TextStyle = TextStyle(fontFamily = Inter, fontSize = 12.sp, lineHeight = 16.sp, fontWeight = FontWeight.Normal),
    val overline: TextStyle = TextStyle(fontFamily = Inter, fontSize = 11.sp, lineHeight = 16.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 0.6.sp),
)

private val LocalAppColors = staticCompositionLocalOf { LightColors }
private val LocalAppType = staticCompositionLocalOf { AppType() }

private val LocalReduceMotion = staticCompositionLocalOf { false }
private val LocalAppElevation = staticCompositionLocalOf { LightElevation }

object AppTheme {
    val colors: AppColors @Composable get() = LocalAppColors.current
    val type: AppType @Composable get() = LocalAppType.current
    val elevation: AppElevation @Composable get() = LocalAppElevation.current

    /** True when the user turned animations off (Developer options / Accessibility). */
    val reduceMotion: Boolean @Composable get() = LocalReduceMotion.current
}

@Composable
fun AppTheme(darkTheme: Boolean = isSystemInDarkTheme(), content: @Composable () -> Unit) {
    val colors = if (darkTheme) DarkColors else LightColors
    val type = AppType()
    // Map tokens onto Material 3 so stock components (TextField, ripple, dialogs) match.
    val scheme = (if (darkTheme) darkColorScheme() else lightColorScheme()).copy(
        primary = colors.accentSolid, onPrimary = colors.onAccent, primaryContainer = colors.accentSoft,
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
    val context = LocalContext.current
    val reduceMotion = remember(context) {
        android.provider.Settings.Global.getFloat(
            context.contentResolver, android.provider.Settings.Global.ANIMATOR_DURATION_SCALE, 1f,
        ) == 0f
    }
    CompositionLocalProvider(
        LocalAppColors provides colors,
        LocalAppType provides type,
        LocalReduceMotion provides reduceMotion,
        LocalAppElevation provides if (darkTheme) DarkElevation else LightElevation,
    ) {
        MaterialTheme(colorScheme = scheme, typography = material, content = content)
    }
}
