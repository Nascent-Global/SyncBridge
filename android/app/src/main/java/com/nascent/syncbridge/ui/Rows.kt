package com.nascent.syncbridge.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.ui.theme.LocalLook

/** How things stand with the computer, in words. */
@Composable
fun Reach.inWords() = stringResource(
  when (this) {
    Reach.Here -> R.string.connected
    Reach.Reconnecting -> R.string.reconnecting
    Reach.Away -> R.string.away_detail
  },
)

/** The same in one or two words, where there's little room. */
@Composable
fun Reach.inShort() = if (this == Reach.Away) stringResource(R.string.away) else inWords()

/**
 * The computer, small, at the top of every feature: its name, how things stand in words, and the
 * way to its settings. [ink] is white on the dark screens. It grows with large text, and then
 * what a screen adds goes below it, so the name keeps its room.
 */
@Composable
fun ComputerChip(
  bridge: Bridge,
  reach: Reach,
  onSettings: () -> Unit,
  ink: Color = LocalLook.current.text,
  /** What this screen adds before the settings icon. */
  more: (@Composable RowScope.() -> Unit)? = null,
) {
  val look = LocalLook.current
  val isLight = ink == look.text
  val hasRowBelow = more != null && isTextLarge(1.6f)
  Row(
    Modifier.fillMaxWidth().statusBarsPadding().padding(start = 24.dp, end = 12.dp, top = 8.dp).heightIn(min = 52.dp),
    verticalAlignment = Alignment.CenterVertically,
  ) {
    Box(Modifier.padding(end = 12.dp).size(44.dp).background(if (isLight) look.soft else Color.White.copy(alpha = .12f), CircleShape), Alignment.Center) {
      val tint = (if (isLight) look.accent else ink).copy(alpha = if (reach == Reach.Away) OFF else 1f)
      Icon(Drawings.Laptop, null, Modifier.size(26.dp), tint)
    }
    Column(Modifier.weight(1f)) {
      Text(
        bridge.computer?.name.orEmpty(),
        color = ink,
        maxLines = if (isTextLarge(1.6f)) 2 else 1,
        overflow = TextOverflow.Ellipsis,
        style = MaterialTheme.typography.bodyLarge,
      )
      Text(reach.inShort(), color = ink.copy(alpha = .7f), style = MaterialTheme.typography.bodySmall)
    }
    if (!hasRowBelow) more?.invoke(this)
    RoundButton(Icons.Settings, stringResource(R.string.to_settings, bridge.computer?.name.orEmpty()), 48.dp, Color.Transparent, ink, onClick = onSettings)
  }
  if (hasRowBelow) Row(Modifier.fillMaxWidth().padding(horizontal = 12.dp), Arrangement.End) { more?.invoke(this) }
}

/**
 * Says that the computer is away, and offers the one thing that can be done about it. Files and
 * Clipboard both show it, where sending would be. Grey means that sending is off.
 */
@Composable
fun AwayNote(bridge: Bridge, modifier: Modifier = Modifier) {
  val look = LocalLook.current
  val words = @Composable {
    Text(
      stringResource(R.string.is_away, bridge.computer?.name.orEmpty()),
      color = look.greyText,
      fontWeight = FontWeight.Medium,
      style = MaterialTheme.typography.bodyLarge,
    )
    Text(stringResource(R.string.nothing_kept), color = look.greyText, style = MaterialTheme.typography.bodySmall)
  }
  val again = @Composable {
    PillButton(
      stringResource(R.string.try_again),
      height = 48.dp,
      style = MaterialTheme.typography.bodyLarge.copy(fontWeight = FontWeight.Medium),
      side = 18.dp,
      onClick = bridge::tryAgain,
    )
  }
  val card = modifier
    .fillMaxWidth()
    .clip(RoundedCornerShape(22.dp))
    .background(look.grey)
    .padding(start = 16.dp, end = 14.dp, top = 14.dp, bottom = 14.dp)
  if (isTextLarge(1.3f)) {
    Column(card, Arrangement.spacedBy(10.dp)) {
      Column { words() }
      again()
    }
  } else {
    Row(card, Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
      Column(Modifier.weight(1f)) { words() }
      again()
    }
  }
}

/** The name of a screen. */
@Composable
fun Title(text: String, modifier: Modifier = Modifier, colour: Color = LocalLook.current.text) {
  Text(text, modifier.semantics { heading() }, color = colour, style = MaterialTheme.typography.headlineLarge)
}

/** Says what the things under it are. */
@Composable
fun Label(text: String, modifier: Modifier = Modifier) {
  Text(text, modifier, color = LocalLook.current.text.copy(alpha = .7f), style = MaterialTheme.typography.bodySmall)
}

@Composable
fun Hairline(modifier: Modifier = Modifier) {
  Box(modifier.fillMaxWidth().height(1.dp).background(LocalLook.current.text.copy(alpha = .12f)))
}

/**
 * One line in a list: something in front, a title with a detail under it, and something at the
 * end. A line under it separates it from the next one.
 */
@Composable
fun Line(
  title: String,
  detail: String?,
  modifier: Modifier = Modifier,
  height: Dp = 72.dp,
  /** How many lines the detail may take. */
  detailLines: Int = Int.MAX_VALUE,
  /** What a touch does, when it's something else than [onClick]. */
  touch: Modifier = Modifier,
  onClick: (() -> Unit)? = null,
  front: (@Composable () -> Unit)? = null,
  end: (@Composable RowScope.() -> Unit)? = null,
) {
  val look = LocalLook.current
  Column(modifier.fillMaxWidth()) {
    Row(
      Modifier
        .fillMaxWidth()
        .then(if (onClick != null) Modifier.clickable(role = Role.Button, onClick = onClick) else touch)
        .heightIn(min = height)
        .padding(vertical = 8.dp),
      Arrangement.spacedBy(14.dp),
      Alignment.CenterVertically,
    ) {
      front?.invoke()
      Column(Modifier.weight(1f)) {
        Text(title, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
        if (detail != null) {
          Text(
            detail,
            color = look.text.copy(alpha = .7f),
            maxLines = detailLines,
            overflow = TextOverflow.Ellipsis,
            style = MaterialTheme.typography.bodySmall,
          )
        }
      }
      end?.invoke(this)
    }
    Hairline()
  }
}

/** A line that is a switch. The whole of it can be tapped, and a screen reader reads it as one switch, on or off. */
@Composable
fun SwitchLine(
  title: String,
  detail: String?,
  isOn: Boolean,
  modifier: Modifier = Modifier,
  height: Dp = 72.dp,
  /** While it can't be used, it's faded, and a screen reader says so. */
  canChange: Boolean = true,
  front: (@Composable () -> Unit)? = null,
  onChange: (Boolean) -> Unit,
) = Line(
  title,
  detail,
  modifier.alpha(if (canChange) 1f else OFF),
  height,
  touch = Modifier.toggleable(isOn, canChange, Role.Switch, onValueChange = onChange),
  front = front,
) { Toggle(isOn) }

/** An icon in a soft circle, for the front of a line. */
@Composable
fun Dot(icon: androidx.compose.ui.graphics.vector.ImageVector, size: Dp = 44.dp) {
  val look = LocalLook.current
  Box(Modifier.size(size).clip(CircleShape).background(look.soft), Alignment.Center) {
    Icon(icon, null, Modifier.size(size * .5f), look.accent)
  }
}

/** How a switch looks. Violet means on. It says nothing to a screen reader: [SwitchLine] does. */
@Composable
private fun Toggle(isOn: Boolean, modifier: Modifier = Modifier) {
  val look = LocalLook.current
  Box(
    modifier.size(52.dp, 32.dp).clip(CircleShape).background(if (isOn) look.accent else look.text.copy(alpha = .22f)).padding(4.dp),
    if (isOn) Alignment.CenterEnd else Alignment.CenterStart,
  ) {
    Box(Modifier.size(24.dp).background(if (look.isDark && isOn) look.front else Color.White, CircleShape))
  }
}
