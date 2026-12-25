package com.nascent.syncbridge.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.graphics.Color

private val DarkColorScheme = darkColorScheme(
  primary = Violet,
  onPrimary = Ink,
  primaryContainer = VioletDark,
  onPrimaryContainer = VioletPale,
  secondary = SlateLight,
  onSecondary = Ink,
  secondaryContainer = GraphiteRaised,
  onSecondaryContainer = Paper,
  tertiary = VioletPale,
  onTertiary = Ink,
  background = Ink,
  onBackground = Paper,
  surface = Graphite,
  onSurface = Paper,
  surfaceVariant = GraphiteRaised,
  onSurfaceVariant = SlateLight
                                             )

private val LightColorScheme = lightColorScheme(
  primary = VioletDeep,
  onPrimary = Color.White,
  primaryContainer = VioletPale,
  onPrimaryContainer = VioletDark,
  secondary = SlateDark,
  onSecondary = Color.White,
  secondaryContainer = Mist,
  onSecondaryContainer = Ink,
  tertiary = VioletDark,
  onTertiary = Color.White,
  background = Paper,
  onBackground = Ink,
  surface = Color.White,
  onSurface = Ink,
  surfaceVariant = Mist,
  onSurfaceVariant = SlateDark
                                               )

/** Light, dark, or whatever the phone is set to. */
enum class ThemeChoice { System, Light, Dark }

/** Wallpaper colours stay off, so SyncBridge always looks like itself. */
@Composable
fun SyncbridgeTheme(
  darkTheme: Boolean = isSystemInDarkTheme(),
  content: @Composable () -> Unit
                   ) {
  val look = if (darkTheme) DarkLook else LightLook
  CompositionLocalProvider(LocalLook provides look, LocalContentColor provides look.text) {
    MaterialTheme(
      colorScheme = if (darkTheme) DarkColorScheme else LightColorScheme,
      typography = Typography,
      content = content
                 )
  }
}
