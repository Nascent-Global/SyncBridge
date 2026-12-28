package com.nascent.syncbridge.ui.theme

import android.content.Context
import android.content.SharedPreferences
import androidx.compose.ui.platform.LocalContext
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import java.io.File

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

/** Where the chosen theme is remembered, and which of Material's colours. Both by their names. */
const val KIND_SETTING = "theme_kind"
const val COLOURS_SETTING = "colours"

/** The same file the rest of the app keeps its settings in. */
private const val SETTINGS = "settings"

/** Where the engine keeps this phone's identity and its pairing, inside the app's own files. */
private const val ENGINE_FOLDER = "engine"

/** Whether the look that was chosen in Settings is the dark one. For screens that aren't inside the main one. */
@Composable
fun chosenIsDark(): Boolean {
  val settings = LocalContext.current.getSharedPreferences(SETTINGS, Context.MODE_PRIVATE)
  return when (ThemeChoice.entries.getOrElse(settings.getInt(THEME_SETTING, 0)) { ThemeChoice.System }) {
    ThemeChoice.System -> isSystemInDarkTheme()
    ThemeChoice.Light -> false
    ThemeChoice.Dark -> true
  }
}

/** Light, dark, or whatever the phone is set to. */
enum class ThemeChoice { System, Light, Dark }

/** The two themes: the app's own first look, and Material Design 3. Light and dark apply to both. */
enum class Theme { Classic, Material }

/**
 * Whether the classic theme can be chosen. The owner switched it off for now: every phone is drawn
 * in Material whatever was saved, and Settings has no "Theme", only "Colour" and "Look". What was
 * chosen before stays saved, so with `true` here it's back. Classic's code stays as it is.
 */
const val CLASSIC_IS_OFFERED = false

/** The themes someone can choose between in Settings. With one there's nothing to choose. */
fun themesOffered(classicIsOffered: Boolean): List<Theme> = if (classicIsOffered) Theme.entries else listOf(Theme.Material)

/** The theme a phone is drawn in when [kept] is what was chosen for it. */
fun drawn(kept: Theme, classicIsOffered: Boolean): Theme = if (classicIsOffered) kept else Theme.Material

/**
 * The theme that's kept for a phone. [written] is what was written down before, and it always
 * holds. Without it, this is the app's first start since it has two themes: a phone that already
 * had SyncBridge, which shows in saved settings or in the engine's files, has the classic theme
 * until someone changes it. A fresh one starts in Material. It's [drawn] that says what shows.
 */
fun themeToStartWith(written: String?, hasSettings: Boolean, hasEngine: Boolean): Theme =
  Theme.entries.firstOrNull { it.name == written } ?: if (hasSettings || hasEngine) Theme.Classic else Theme.Material

/** The set of colours that was [written] down, or the one a phone starts with. */
fun coloursToStartWith(written: String?): Colours = Colours.entries.firstOrNull { it.name == written } ?: Colours.SoftViolet

/**
 * Writes the theme down the first time the app starts, so that it never changes by itself later.
 * Call it before anything else is saved: what's saved is how an earlier SyncBridge is told from none.
 * While Classic isn't offered, nobody starts in it: Material is what's written down for a phone
 * where nobody chose. What was written down before is left as it is.
 */
fun settleTheme(context: Context) {
  val settings = context.getSharedPreferences(SETTINGS, Context.MODE_PRIVATE)
  if (settings.contains(KIND_SETTING)) return
  val theme = drawn(themeToStartWith(null, settings.all.isNotEmpty(), File(context.filesDir, ENGINE_FOLDER).exists()), CLASSIC_IS_OFFERED)
  // At once, not later: the next thing that's saved must not be taken for an earlier SyncBridge.
  settings.edit().putString(KIND_SETTING, theme.name).putString(COLOURS_SETTING, coloursToStartWith(null).name).commit()
}

/** The theme that's kept. Before [settleTheme] has run there's none, and that reads as the classic one. It isn't the one that's drawn while Classic isn't offered: see [drawn]. */
fun SharedPreferences.theme(): Theme = themeToStartWith(getString(KIND_SETTING, null), hasSettings = true, hasEngine = true)

fun SharedPreferences.colours(): Colours = coloursToStartWith(getString(COLOURS_SETTING, null))

/** The theme and the colours that were chosen in Settings, as they are when a screen starts. For screens that aren't inside the main one. */
@Composable
fun chosenTheme(): Theme {
  val context = LocalContext.current
  return remember { context.getSharedPreferences(SETTINGS, Context.MODE_PRIVATE).theme() }
}

@Composable
fun chosenColours(): Colours {
  val context = LocalContext.current
  return remember { context.getSharedPreferences(SETTINGS, Context.MODE_PRIVATE).colours() }
}

/** The colours of Material that are showing. There are none while the theme is the classic one. */
val LocalColours = staticCompositionLocalOf<Colours?> { null }

/** Whether what's showing is Material. A part asks this before it draws its Material form. */
val isMaterial: Boolean
  @Composable @ReadOnlyComposable get() = LocalColours.current != null

/**
 * Material's roles under the names the screens use. A screen that has no Material form of its own
 * yet shows in the right colours this way.
 */
internal fun ColorScheme.look(isDark: Boolean) = Look(
  isDark = isDark,
  front = surface,
  back = surfaceContainer,
  raised = surfaceContainerLow,
  text = onSurface,
  quiet = onSurfaceVariant,
  accent = primary,
  fill = primary,
  onFill = onPrimary,
  soft = secondaryContainer,
  faint = surfaceContainer,
  circle = surfaceContainerHighest,
  halo = primaryContainer,
  fromComputer = primaryContainer,
  fromPhone = surfaceContainerHigh,
  grey = surfaceContainerHighest,
  greyText = onSurface,
  danger = error,
  off = outline,
  knob = onPrimary,
  line = outlineVariant,
  shade = scrim.copy(alpha = .4f),
  body = onPrimaryContainer,
  bodyAway = outline,
  screenAway = outlineVariant,
  notch = surface.copy(alpha = .3f),
  // Material's drawings are flat: nothing shines under the computer.
  shine = Color.Transparent,
  glow = primary.copy(alpha = .12f),
  paper = primaryContainer,
  slotPaper = secondaryContainer,
  slotLight = inversePrimary,
)

/** Made once, so that a look stays the same thing for as long as its colours are showing. */
private val materialLooks by lazy { Colours.entries.associateWith { it.light.look(false) to it.dark.look(true) } }

private fun Colours.look(isDark: Boolean) = materialLooks.getValue(this).let { (light, dark) -> if (isDark) dark else light }

/** The look of the screens that are always dark, for whoever draws behind one of them. */
val nightLook: Look
  @Composable @ReadOnlyComposable get() = LocalColours.current?.look(true) ?: DarkLook

/**
 * Wallpaper colours stay off, so SyncBridge always looks like itself. Without [theme] and
 * [colours], it shows what was chosen in Settings when this screen started. Every screen of the
 * app comes through here, so this is where a kept Classic is drawn in Material while Classic isn't offered.
 */
@Composable
fun SyncbridgeTheme(
  isDark: Boolean = isSystemInDarkTheme(),
  theme: Theme = chosenTheme(),
  colours: Colours = chosenColours(),
  content: @Composable () -> Unit,
) = Showing(colours.takeIf { drawn(theme, CLASSIC_IS_OFFERED) == Theme.Material }, isDark, content)

/**
 * The screens that are dark whatever was chosen: scanning, and the remote, so that it doesn't light
 * up a room. In Material that's the dark side of the chosen colours.
 */
@Composable
fun AlwaysDark(content: @Composable () -> Unit) = Showing(LocalColours.current, isDark = true, content)

/**
 * Shows [content] in Material's [colours], or in the classic theme when there are none. Both go
 * through here, so that choosing the other theme changes the colours under the screens and leaves
 * the screens where they are.
 */
@Composable
private fun Showing(colours: Colours?, isDark: Boolean, content: @Composable () -> Unit) {
  val look = colours?.look(isDark) ?: if (isDark) DarkLook else LightLook
  val scheme = if (colours == null) look.scheme() else if (isDark) colours.dark else colours.light
  CompositionLocalProvider(LocalLook provides look, LocalColours provides colours, LocalContentColor provides look.text) {
    MaterialTheme(scheme, typography = if (colours == null) Typography else MaterialType, content = content)
  }
}
