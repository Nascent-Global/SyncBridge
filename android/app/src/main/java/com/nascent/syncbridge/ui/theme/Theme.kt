package com.nascent.syncbridge.ui.theme

import android.content.Context
import androidx.compose.ui.platform.LocalContext
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider

/** What Android's own parts take their colours from, like the marks around selected text. */
private fun Look.scheme() = (if (isDark) darkColorScheme() else lightColorScheme()).copy(
  primary = accent,
  onPrimary = if (isDark) front else onFill,
  background = front,
  onBackground = text,
  surface = front,
  onSurface = text,
  onSurfaceVariant = quiet,
  error = danger,
)

/** Where the chosen look is remembered, among the other settings. */
const val THEME_SETTING = "theme"

/** Whether the look that was chosen in Settings is the dark one. For screens that aren't inside the main one. */
@Composable
fun chosenIsDark(): Boolean {
  val settings = LocalContext.current.getSharedPreferences("settings", Context.MODE_PRIVATE)
  return when (ThemeChoice.entries.getOrElse(settings.getInt(THEME_SETTING, 0)) { ThemeChoice.System }) {
    ThemeChoice.System -> isSystemInDarkTheme()
    ThemeChoice.Light -> false
    ThemeChoice.Dark -> true
  }
}

/** Light, dark, or whatever the phone is set to. */
enum class ThemeChoice { System, Light, Dark }

/** Wallpaper colours stay off, so SyncBridge always looks like itself. */
@Composable
fun SyncbridgeTheme(isDark: Boolean = isSystemInDarkTheme(), content: @Composable () -> Unit) =
  Showing(if (isDark) DarkLook else LightLook, content)

/** The screens that are dark whatever was chosen: scanning, and the remote, so that it doesn't light up a room. */
@Composable
fun AlwaysDark(content: @Composable () -> Unit) = Showing(DarkLook, content)

@Composable
private fun Showing(look: Look, content: @Composable () -> Unit) =
  CompositionLocalProvider(LocalLook provides look, LocalContentColor provides look.text) {
    MaterialTheme(look.scheme(), typography = Typography, content = content)
  }
