package com.nascent.syncbridge.ui.theme

import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color

/**
 * Every colour the screens use, once for light and once for dark. A screen never names a colour of
 * its own. The names and the numbers behind them are in DESIGN.md, 5.2 and 6.1, and `LookTest`
 * works the contrast out again.
 */
@Immutable
data class Look(
  val isDark: Boolean,
  /** Behind lists and content, and for sheets in light. The largest area. */
  val front: Color,
  /** The tinted ground, behind Connect. */
  val back: Color,
  /** For a sheet that lies on [front]. */
  val raised: Color,
  val text: Color,
  /** Second lines, times, and what explains something. */
  val quiet: Color,
  /** Violet in front: icons, links, a switch that's on, a line that fills. It means live, or yours to press. */
  val accent: Color,
  /** Violet behind: the main button, Home's header. White words lie on it in both looks. */
  val fill: Color,
  val onFill: Color,
  /** A quiet button, a track, the circle behind an icon. */
  val soft: Color,
  /** Fainter still: the remote's pad. */
  val faint: Color,
  /** Round buttons that lie on [back]. */
  val circle: Color,
  /** Around the round scan button. */
  val halo: Color,
  /** Behind copied text. The darker one is from the computer, and so is the bubble with a file. The lighter one is from this phone. */
  val fromComputer: Color,
  val fromPhone: Color,
  /** Where sending is off, and the words there. */
  val grey: Color,
  val greyText: Color,
  val danger: Color,
  /** The track of a switch that's off, and the knob of one that's on. */
  val off: Color,
  val knob: Color,
  val line: Color,
  /** Over the screen while a question is asked. */
  val shade: Color,
  /** The computer: its body, both when it's away, its notch, and the shadow or the glow around it. */
  val body: Color,
  val bodyAway: Color,
  val screenAway: Color,
  val notch: Color,
  val shine: Color,
  val glow: Color,
  /** A paper to send, the one in the slot, and the small light on the slot. */
  val paper: Color,
  val slotPaper: Color,
  val slotLight: Color,
)

val LightLook = Look(
  isDark = false,
  front = Color.White,
  back = Lilac,
  raised = Color.White,
  text = Ink,
  quiet = Color(0xFF565E6C),
  accent = VioletDeep,
  fill = VioletDeep,
  onFill = Color.White,
  soft = Color(0xFFF0ECFD),
  faint = Color(0xFFF0ECFD),
  circle = Color.White,
  halo = Color.White.copy(alpha = .55f),
  fromComputer = Lilac,
  fromPhone = Color(0xFFF0ECFD),
  grey = Color(0xFFCBC6DA),
  greyText = Color(0xFF2F2A45),
  danger = Color(0xFFB3261E),
  off = Color(0xFF6E7686),
  knob = Color.White,
  line = Color(0xFFE4E6EB),
  shade = Color(0xFF1A103A).copy(alpha = .35f),
  body = Night,
  bodyAway = Color(0xFF6E678C),
  screenAway = Color(0xFFC9BFEA),
  notch = Color.White.copy(alpha = .25f),
  shine = VioletDark,
  glow = VioletDeep.copy(alpha = .12f),
  paper = VioletPale,
  slotPaper = Color(0xFFF0ECFD),
  slotLight = VioletPale,
)

/** Set B of DESIGN.md, 5.2. The screens that are always dark use it too, so there's one dark. */
val DarkLook = Look(
  isDark = true,
  front = Color(0xFF2E2748),
  back = Color(0xFF3B3259),
  raised = Color(0xFF483E69),
  text = Paper,
  quiet = Color(0xFFCFC9E3),
  accent = Color(0xFFCBBBFF),
  fill = VioletDeep,
  onFill = Color.White,
  soft = Color.White.copy(alpha = .11f),
  faint = Color.White.copy(alpha = .06f),
  circle = Color.White.copy(alpha = .11f),
  halo = Color.White.copy(alpha = .14f),
  fromComputer = Color(0xFF52438C),
  fromPhone = Color(0xFF3B3259),
  grey = Color(0xFF443F52),
  greyText = Color(0xFFE4DEF5),
  danger = Color(0xFFFFB4AB),
  off = Color(0xFF9D95C0),
  knob = Color(0xFF2E2748),
  line = Color.White.copy(alpha = .12f),
  shade = Ink.copy(alpha = .6f),
  body = Lilac,
  bodyAway = Color(0xFF8C84B0),
  screenAway = Color(0xFF483E69),
  notch = Night.copy(alpha = .25f),
  shine = Color(0xFF7C5CE0),
  glow = Violet.copy(alpha = .2f),
  paper = Color(0xFF483E69),
  slotPaper = Color(0xFF483E69),
  slotLight = Color(0xFFCBBBFF),
)

val LocalLook = staticCompositionLocalOf { LightLook }
