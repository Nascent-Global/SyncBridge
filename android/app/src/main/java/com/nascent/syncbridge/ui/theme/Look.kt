package com.nascent.syncbridge.ui.theme

import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color

/** Every colour the screens use. There's one set for light and one for dark. */
@Immutable
data class Look(
  val isDark: Boolean,
  /** Behind Connect, Home and Settings. */
  val back: Color,
  /** Behind Files, and for sheets. */
  val front: Color,
  /** For a sheet that lies on [front]. */
  val raised: Color,
  val text: Color,
  val soft: Color,
  val softText: Color,
  /** Round buttons that lie on [back]. */
  val circle: Color,
  /** For icons. Violet means live, or yours to press. */
  val accent: Color,
  val ring: Color,
  val stripe: Color,
  val glow: Color,
  /** The computer: its body, and its body when it's away. */
  val body: Color,
  val bodyAway: Color,
  val screenAway: Color,
  /** Where sending is off. */
  val grey: Color,
  val greyText: Color,
  val danger: Color,
  /** Behind copied text: the darker one is from the computer, the lighter one from this phone. */
  val fromComputer: Color,
  val fromPhone: Color,
)

val LightLook = Look(
  isDark = false,
  back = Lilac,
  front = Color.White,
  raised = Color.White,
  text = Ink,
  soft = Color(0xFFF0ECFD),
  softText = VioletDark,
  circle = Color.White,
  accent = VioletDeep,
  ring = VioletDeep,
  stripe = Lilac,
  glow = VioletDeep.copy(alpha = .12f),
  body = Night,
  bodyAway = Color(0xFF6E678C),
  screenAway = Color(0xFFC9BFEA),
  grey = Color(0xFFCBC6DA),
  greyText = Color(0xFF2F2A45),
  danger = Color(0xFFB3261E),
  fromComputer = Lilac,
  fromPhone = Color(0xFFF0ECFD),
)

val DarkLook = Look(
  isDark = true,
  back = Dusk,
  front = Night,
  raised = Color(0xFF332A5C),
  text = Paper,
  soft = Color.White.copy(alpha = .11f),
  softText = Color(0xFFE4DCFF),
  circle = Color.White.copy(alpha = .11f),
  accent = Color(0xFFB9A4FF),
  ring = Violet,
  stripe = Color(0xFF3A2F70),
  glow = Violet.copy(alpha = .2f),
  body = Lilac,
  bodyAway = Color(0xFF8C84B0),
  screenAway = Color(0xFF3D3568),
  grey = Color(0xFF352E5C),
  greyText = Color(0xFFD5CDF0),
  danger = Color(0xFFFFB4AB),
  fromComputer = Color(0xFF453888),
  fromPhone = Dusk,
)

val LocalLook = staticCompositionLocalOf { LightLook }
