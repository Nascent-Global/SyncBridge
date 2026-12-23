package com.nascent.syncbridge.ui.theme

import android.app.Activity
import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext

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

@Composable
fun SyncbridgeTheme(
  darkTheme: Boolean = isSystemInDarkTheme(),
  // Wallpaper-based colors; off so the SyncBridge palette is used
  dynamicColor: Boolean = false,
  content: @Composable () -> Unit
                   ) {
  val colorScheme = when {
    dynamicColor && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S -> {
      val context = LocalContext.current
      if (darkTheme) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
    }

    darkTheme -> DarkColorScheme
    else -> LightColorScheme
  }

  MaterialTheme(
    colorScheme = colorScheme,
    typography = Typography,
    content = content
               )
}