package com.nascent.syncbridge.ui

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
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
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.inset
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.isMaterial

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
 * way to its settings. It grows with large text, and then what a screen adds goes below it, so the
 * name keeps its room.
 */
@Composable
fun ComputerChip(
  bridge: Bridge,
  reach: Reach,
  onSettings: () -> Unit,
  /** What this screen adds before the settings icon. */
  more: (@Composable RowScope.() -> Unit)? = null,
) {
  val look = LocalLook.current
  val hasRowBelow = more != null && isTextLarge(1.6f)
  if (isMaterial) {
    val scheme = MaterialTheme.colorScheme
    val name = bridge.computer?.name.orEmpty()
    Row(
      Modifier.fillMaxWidth().statusBarsPadding().padding(start = 16.dp, end = 4.dp).heightIn(min = 64.dp),
      Arrangement.spacedBy(12.dp),
      Alignment.CenterVertically,
    ) {
      // Its shape says how it is, and the words say the same.
      SmallComputer(44.dp, reach == Reach.Away)
      Column(Modifier.weight(1f)) {
        Text(name, maxLines = if (isTextLarge(1.6f)) 2 else 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.titleMedium)
        Text(reach.inShort(), color = scheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium)
      }
      if (!hasRowBelow) more?.invoke(this)
      MaterialIconButton(Icons.Settings, stringResource(R.string.to_settings, name), onClick = onSettings)
    }
    if (hasRowBelow) Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp), Arrangement.End) { more?.invoke(this) }
    return
  }
  Row(
    Modifier.fillMaxWidth().statusBarsPadding().padding(start = 24.dp, end = 12.dp, top = 8.dp).heightIn(min = 52.dp),
    verticalAlignment = Alignment.CenterVertically,
  ) {
    Box(Modifier.padding(end = 12.dp).size(44.dp).background(look.soft, CircleShape), Alignment.Center) {
      Icon(Drawings.Laptop, null, Modifier.size(26.dp), look.accent.copy(alpha = if (reach == Reach.Away) OFF else 1f))
    }
    Column(Modifier.weight(1f)) {
      Text(
        bridge.computer?.name.orEmpty(),
        maxLines = if (isTextLarge(1.6f)) 2 else 1,
        overflow = TextOverflow.Ellipsis,
        style = MaterialTheme.typography.bodyLarge,
      )
      Text(reach.inShort(), color = look.quiet, style = MaterialTheme.typography.bodySmall)
    }
    if (!hasRowBelow) more?.invoke(this)
    RoundButton(Icons.Settings, stringResource(R.string.to_settings, bridge.computer?.name.orEmpty()), 48.dp, Color.Transparent, look.text, iconSize = 24.dp, onClick = onSettings)
  }
  if (hasRowBelow) Row(Modifier.fillMaxWidth().padding(horizontal = 12.dp), Arrangement.End) { more?.invoke(this) }
}

/** The bar on top of a page in the Material theme: the way back, and the page's name, which a screen reader reads as its heading. */
@Composable
fun BackBar(title: String, onBack: () -> Unit) {
  Row(Modifier.padding(horizontal = 4.dp).heightIn(min = 64.dp), Arrangement.spacedBy(4.dp), Alignment.CenterVertically) {
    MaterialIconButton(Icons.Back, stringResource(R.string.back), ink = MaterialTheme.colorScheme.onSurface, onClick = onBack)
    Text(title, Modifier.semantics { heading() }, style = MaterialTheme.typography.titleLarge)
  }
}

/**
 * Who is asking, on top of a sheet in the Material theme: the computer in its small shape, its
 * name, and under it in a few [words] what it wants or how things stand. The shape is the plain
 * square while the computer [isAway].
 */
@Composable
fun WhoAsks(name: String, words: String?, modifier: Modifier = Modifier, isAway: Boolean = false, saying: Modifier = Modifier) {
  Row(modifier.fillMaxWidth(), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
    SmallComputer(40.dp, isAway)
    Column(Modifier.weight(1f)) {
      Text(name, maxLines = if (isTextLarge(1.6f)) 2 else 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.titleMedium)
      if (words != null) Text(words, saying, color = MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium)
    }
  }
}

/**
 * Says that the computer is away, and offers the one thing that can be done about it. Files,
 * Clipboard and Remote show it, where sending would be. Grey means that sending is off.
 */
@Composable
fun AwayNote(bridge: Bridge, modifier: Modifier = Modifier, onAgain: () -> Unit = bridge::tryAgain) {
  val look = LocalLook.current
  val material = isMaterial
  val words = @Composable {
    if (material) {
      Text(stringResource(R.string.is_away, bridge.computer?.name.orEmpty()), style = MaterialTheme.typography.titleMedium)
      Text(stringResource(R.string.nothing_kept), color = MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium)
    } else {
      Text(
        stringResource(R.string.is_away, bridge.computer?.name.orEmpty()),
        color = look.greyText,
        fontWeight = FontWeight.Medium,
        style = MaterialTheme.typography.bodyLarge,
      )
      Text(stringResource(R.string.nothing_kept), color = look.greyText, style = MaterialTheme.typography.bodySmall)
    }
  }
  val again = @Composable {
    PillButton(
      stringResource(R.string.try_again),
      height = 48.dp,
      style = MaterialTheme.typography.bodyLarge.copy(fontWeight = FontWeight.Medium),
      side = if (material) 20.dp else 18.dp,
      onClick = onAgain,
    )
  }
  val card = if (material) {
    modifier
      .fillMaxWidth()
      .clip(RoundedCornerShape(28.dp))
      .background(MaterialTheme.colorScheme.surfaceContainerHighest)
      .padding(start = 20.dp, end = 16.dp, top = 16.dp, bottom = 16.dp)
  } else {
    modifier
      .fillMaxWidth()
      .clip(RoundedCornerShape(24.dp))
      .background(look.grey)
      .padding(start = 16.dp, end = 14.dp, top = 14.dp, bottom = 14.dp)
  }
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

/**
 * Says what the things under it are. With [isName] it's the name of a group, which Material shows
 * in the live colour, as it's written and never in capitals. The classic theme shows both the same.
 */
@Composable
fun Label(text: String, modifier: Modifier = Modifier, isName: Boolean = false) {
  if (isMaterial && isName) {
    Text(text, modifier, color = MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.labelLarge)
  } else {
    Text(text, modifier, color = LocalLook.current.quiet, style = MaterialTheme.typography.bodySmall)
  }
}

/** Whether what's drawn is inside of a [Group]. */
private val LocalInGroup = staticCompositionLocalOf { false }

/**
 * Lines that belong together, in the Material theme: they share one container with big corners
 * outside and small ones between them. A [Line] or a [SwitchLine] in it gets its ground by itself,
 * and anything else goes into a [Cell].
 */
@Composable
fun Group(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) =
  CompositionLocalProvider(LocalInGroup provides true) {
    Column(modifier.fillMaxWidth().clip(RoundedCornerShape(20.dp)), Arrangement.spacedBy(2.dp), content = content)
  }

/**
 * One place in a group whose lines are in a list that only makes the ones in sight, where a [Group]
 * can't be around all of them. The first and the last one get the group's big corners. Give the
 * list 2 dp between its lines. In the classic theme it's only what's in it.
 */
@Composable
fun GroupItem(isFirst: Boolean, isLast: Boolean, content: @Composable () -> Unit) {
  if (!isMaterial) return content()
  val (top, bottom) = (if (isFirst) 20.dp else 4.dp) to (if (isLast) 20.dp else 4.dp)
  CompositionLocalProvider(LocalInGroup provides true) {
    Box(Modifier.clip(RoundedCornerShape(top, top, bottom, bottom))) { content() }
  }
}

/** The ground of one place in a [Group]. */
@Composable
private fun Modifier.inGroup() = clip(RoundedCornerShape(4.dp)).background(MaterialTheme.colorScheme.surfaceContainer)

/** A place in a [Group] for what isn't a line, like a few choices under their name. */
@Composable
fun Cell(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) =
  Column(modifier.fillMaxWidth().inGroup().heightIn(min = 64.dp).padding(horizontal = 16.dp, vertical = 12.dp), content = content)

@Composable
fun Hairline(modifier: Modifier = Modifier) {
  Box(modifier.fillMaxWidth().height(1.dp).background(LocalLook.current.line))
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
  /** Without a line under it, when what follows belongs to it. */
  hasLine: Boolean = true,
  /** What a touch does, when it's something else than [onClick]. */
  touch: Modifier = Modifier,
  onClick: (() -> Unit)? = null,
  front: (@Composable () -> Unit)? = null,
  end: (@Composable RowScope.() -> Unit)? = null,
) {
  val look = LocalLook.current
  if (isMaterial) {
    // In a group the line has the group's ground and room, and the group keeps the lines apart.
    val inGroup = LocalInGroup.current
    Column(modifier.fillMaxWidth()) {
      Row(
        Modifier
          .fillMaxWidth()
          .then(if (inGroup) Modifier.inGroup() else Modifier)
          .then(if (onClick != null) Modifier.clickable(role = Role.Button, onClick = onClick) else touch)
          .heightIn(min = if (inGroup) 64.dp else height)
          .padding(horizontal = if (inGroup) 16.dp else 0.dp, vertical = if (inGroup) 12.dp else 8.dp),
        Arrangement.spacedBy(16.dp),
        Alignment.CenterVertically,
      ) {
        front?.invoke()
        Column(Modifier.weight(1f)) {
          Text(title, style = MaterialTheme.typography.bodyLarge)
          if (detail != null) Text(detail, color = MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium)
        }
        end?.invoke(this)
      }
      if (hasLine && !inGroup) Hairline()
    }
    return
  }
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
            color = look.quiet,
            style = MaterialTheme.typography.bodySmall,
          )
        }
      }
      end?.invoke(this)
    }
    if (hasLine) Hairline()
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
  hasLine: Boolean = true,
  /** While it can't be used, it's faded, and a screen reader says so. */
  canChange: Boolean = true,
  front: (@Composable () -> Unit)? = null,
  onChange: (Boolean) -> Unit,
) = Line(
  title,
  detail,
  modifier.alpha(if (canChange) 1f else OFF),
  height,
  hasLine,
  touch = Modifier.toggleable(isOn, canChange, Role.Switch, onValueChange = onChange),
  front = front,
) { Toggle(isOn) }

/** How a switch looks. Violet means on. It says nothing to a screen reader: [SwitchLine] does. */
@Composable
internal fun Toggle(isOn: Boolean) {
  val look = LocalLook.current
  if (isMaterial) return MaterialToggle(isOn)
  val along by animateFloatAsState(if (isOn) 1f else 0f, Motion.knob, label = "knob")
  val track by animateColorAsState(if (isOn) look.accent else look.off, Motion.tint, label = "track")
  // To the end of the line, whichever side that is.
  val way = if (LocalLayoutDirection.current == LayoutDirection.Rtl) -1 else 1
  Box(Modifier.size(52.dp, 32.dp).background(track, CircleShape).padding(4.dp)) {
    Box(
      Modifier
        .graphicsLayer { translationX = 20.dp.toPx() * along * way }
        .size(24.dp)
        .background(if (isOn) look.knob else look.onFill, CircleShape),
    )
  }
}

/**
 * Material's switch, 52 by 32. Off, it has a line around it and a small knob. On, it's filled, the
 * knob is large and carries a tick, so on and off never rest on colour alone.
 */
@Composable
private fun MaterialToggle(isOn: Boolean) {
  val scheme = MaterialTheme.colorScheme
  val along by animateFloatAsState(if (isOn) 1f else 0f, Motion.knob, label = "knob")
  val lit by animateFloatAsState(if (isOn) 1f else 0f, Motion.fade, label = "lit")
  // To the end of the line, whichever side that is.
  val way = if (LocalLayoutDirection.current == LayoutDirection.Rtl) -1 else 1
  // Where the knob's middle is, from the middle of the switch.
  val place = { mix(-12f, 10f, along) * way }
  Box(
    Modifier.size(52.dp, 32.dp).drawBehind {
      drawRoundRect(lerp(scheme.surfaceContainerHighest, scheme.primary, lit), cornerRadius = CornerRadius(size.height / 2))
      if (lit < 1f) {
        val line = 2.dp.toPx()
        inset(line / 2) { drawRoundRect(scheme.outline, cornerRadius = CornerRadius(size.height / 2), style = Stroke(line), alpha = 1f - lit) }
      }
      drawCircle(lerp(scheme.outline, scheme.onPrimary, lit), mix(8f, 12f, along).dp.toPx(), center + Offset(place().dp.toPx(), 0f))
    },
    Alignment.Center,
  ) {
    Icon(Icons.Check, null, Modifier.graphicsLayer { translationX = place().dp.toPx(); alpha = lit }.size(14.dp), scheme.primary)
  }
}
