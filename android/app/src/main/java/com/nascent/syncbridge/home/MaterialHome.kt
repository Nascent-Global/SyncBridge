package com.nascent.syncbridge.home

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Fact
import com.nascent.syncbridge.link.FactKind
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.settings.Need
import com.nascent.syncbridge.settings.Permissions
import com.nascent.syncbridge.settings.why
import com.nascent.syncbridge.ui.FlatLaptop
import com.nascent.syncbridge.ui.Form
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.MaterialIconButton
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.OutlineButton
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.Shaped
import com.nascent.syncbridge.ui.ThickLine
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.isTextLarge
import kotlinx.coroutines.delay

/**
 * How the computer's card on Home shows how things stand. Its shape and its colour say it, and so
 * do the words, so it never rests on one of them.
 */
internal data class Hero(
  /** Scalloped while the computer is here or being looked for, a plain square when it's away. */
  val form: Form,
  /** The card is grey when the computer is away, and has the computer's colour otherwise. */
  val isGrey: Boolean,
  /** The laptop's screen carries the mark. */
  val isLit: Boolean,
  /** The screen is dimmed: it was here a moment ago, and the phone is looking for it again. */
  val isDim: Boolean,
)

internal fun heroOf(reach: Reach) = when (reach) {
  Reach.Here -> Hero(Form.Cookie9, isGrey = false, isLit = true, isDim = false)
  Reach.Reconnecting -> Hero(Form.Cookie9, isGrey = false, isLit = true, isDim = true)
  Reach.Away -> Hero(Form.Square, isGrey = true, isLit = false, isDim = false)
}

/** How much of the live colour is left on a screen that's dimmed. */
private const val DIM = .38f

/**
 * Home in the Material theme. It's the computer's page, as in the classic theme, and has no way
 * to send anything. One card holds the computer in its shape, its name, how things stand, and
 * "Disconnect". Under it, only while something isn't allowed yet, the card that says what. Then
 * what the computer says about itself.
 */
@Composable
internal fun MaterialHome(
  bridge: Bridge,
  reach: Reach,
  permissions: Permissions,
  onMissing: () -> Unit,
  onSettings: () -> Unit,
  onDisconnect: () -> Unit,
) {
  val name = bridge.computer?.name.orEmpty()
  Column(
    Modifier.fillMaxSize().statusBarsPadding().verticalScroll(rememberScrollState()).padding(start = 16.dp, end = 16.dp, top = 4.dp, bottom = 16.dp),
    Arrangement.spacedBy(12.dp),
  ) {
    ComputerCard(bridge, reach, onSettings, onDisconnect)
    NotAllowedYet(permissions, name, onMissing)
    About(bridge, isOld = reach == Reach.Away)
  }
}

/** The computer, its name, how things stand, and what can be done about that. */
@Composable
private fun ComputerCard(bridge: Bridge, reach: Reach, onSettings: () -> Unit, onDisconnect: () -> Unit) {
  val scheme = MaterialTheme.colorScheme
  val hero = heroOf(reach)
  val name = bridge.computer?.name.orEmpty()
  val ground by animateColorAsState(if (hero.isGrey) scheme.surfaceContainerHighest else scheme.primaryContainer, Motion.tint, label = "ground")
  val ink = if (hero.isGrey) scheme.onSurface else scheme.onPrimaryContainer
  val soft = if (hero.isGrey) scheme.onSurfaceVariant else scheme.onPrimaryContainer
  // Counts the minutes, so "for 5 min" stays true while the screen is open.
  var now by remember { mutableLongStateOf(System.currentTimeMillis()) }
  LaunchedEffect(Unit) {
    while (true) {
      delay(20_000)
      now = System.currentTimeMillis()
    }
  }
  Box(Modifier.fillMaxWidth().clip(RoundedCornerShape(28.dp)).background(ground)) {
    Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 20.dp), horizontalAlignment = Alignment.CenterHorizontally) {
      val body by animateColorAsState(if (hero.isGrey) scheme.onSurfaceVariant else scheme.onPrimaryContainer, Motion.tint, label = "body")
      val screen by animateColorAsState(
        when {
          hero.isGrey -> scheme.outlineVariant
          hero.isDim -> lerp(scheme.surface, scheme.primary, DIM)
          else -> scheme.primary
        },
        Motion.tint,
        label = "screen",
      )
      val lit by animateFloatAsState(if (hero.isLit) 1f else 0f, Motion.light, label = "lit")
      Shaped(hero.form, scheme.surface, Modifier.size(136.dp)) {
        FlatLaptop(86.dp, body = body, screen = screen, lit = lit)
      }
      Text(
        if (reach == Reach.Away) stringResource(R.string.is_away, name) else name,
        Modifier.padding(top = 12.dp).semantics { heading() },
        color = ink,
        maxLines = 5,
        overflow = TextOverflow.Ellipsis,
        style = MaterialTheme.typography.headlineSmall,
        textAlign = TextAlign.Center,
      )
      if (reach != Reach.Away) {
        Text(
          if (reach == Reach.Reconnecting) stringResource(R.string.looking_for, name) else reach.inWords(),
          color = ink,
          style = MaterialTheme.typography.titleMedium,
          textAlign = TextAlign.Center,
        )
      }
      val since = if (reach == Reach.Away) bridge.lastHere else bridge.hereSince
      if (since != null && reach != Reach.Reconnecting) {
        Text(howLong(now - since, reach == Reach.Away), color = soft, style = MaterialTheme.typography.bodyMedium, textAlign = TextAlign.Center)
      }
      AnimatedContent(
        reach == Reach.Away,
        Modifier.padding(top = 16.dp),
        transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) using SizeTransform(clip = false) { _, _ -> Motion.grow } },
        contentAlignment = Alignment.TopCenter,
        label = "what to do",
      ) { away ->
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
          // "Disconnect" is always there, on a line of its own, and nothing else that can be tapped is
          // nearer to it than 24. One tap only asks.
          FlowRow(horizontalArrangement = Arrangement.spacedBy(24.dp, Alignment.CenterHorizontally), verticalArrangement = Arrangement.spacedBy(24.dp)) {
            if (away) PillButton(stringResource(R.string.try_again), height = 48.dp, side = 20.dp, onClick = bridge::tryAgain)
            OutlineButton(stringResource(R.string.disconnect), Icons.Close, ink, stringResource(R.string.disconnect_label, name), onClick = onDisconnect)
          }
          if (away) {
            Text(stringResource(R.string.nothing_kept), Modifier.padding(top = 12.dp), color = soft, style = MaterialTheme.typography.bodyMedium, textAlign = TextAlign.Center)
          }
        }
      }
    }
    MaterialIconButton(
      Icons.Settings,
      stringResource(R.string.to_settings, name),
      Modifier.align(Alignment.TopEnd).padding(top = 8.dp, end = 8.dp),
      ink = ink,
      onClick = onSettings,
    )
  }
}

/**
 * What stands in the way of something that's switched on: the most important thing with its one
 * button, and how many more there are. It's only there while something is, in the colour that
 * means "needs you", and says what the Permissions page says, because both read the same.
 */
@Composable
private fun NotAllowedYet(permissions: Permissions, name: String, onMore: () -> Unit) {
  val scheme = MaterialTheme.colorScheme
  val ink = scheme.onTertiaryContainer
  AnimatedContent(
    permissions.missing,
    transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) using SizeTransform(clip = false) { _, _ -> Motion.grow } },
    label = "missing",
  ) { missing ->
    val first = missing.firstOrNull()
    if (first == null) {
      Box(Modifier.fillMaxWidth())
      return@AnimatedContent
    }
    val isFile = first.need == Need.Notices
    Column(Modifier.fillMaxWidth().background(scheme.tertiaryContainer, RoundedCornerShape(20.dp)).padding(16.dp)) {
      if (isFile) {
        // This sentence names what's missing by itself.
        Text(stringResource(R.string.missing_notices, name), color = ink, style = MaterialTheme.typography.bodyLarge)
      } else {
        // The others are said as on the Permissions page: what it's called, and why.
        Text(stringResource(first.need.title), color = ink, style = MaterialTheme.typography.titleMedium)
        Text(permissions.why(first.need, name), Modifier.padding(top = 2.dp), color = ink, style = MaterialTheme.typography.bodyMedium)
      }
      FlowRow(Modifier.padding(top = 12.dp), Arrangement.spacedBy(8.dp), Arrangement.spacedBy(4.dp)) {
        PillButton(stringResource(if (isFile) R.string.allow else first.button ?: R.string.allow), height = 48.dp, side = 20.dp) { permissions.allow(first.need) }
        val more = missing.size - 1
        if (more > 0) {
          // A button of words only. On this ground the card's own colour for words is the one that can be read in light and in dark.
          Box(Modifier.clip(CircleShape).clickable(role = Role.Button, onClick = onMore).heightIn(min = 48.dp).padding(horizontal = 12.dp), Alignment.Center) {
            Text(pluralStringResource(R.plurals.and_more, more, more), color = ink, style = MaterialTheme.typography.labelLarge)
          }
        }
      }
    }
  }
}

/**
 * What the computer says about itself, in one card. When that [isOld], it's what it said when it
 * was last here: the card says so, and the values and the lines are grey.
 */
@Composable
private fun About(bridge: Bridge, isOld: Boolean) {
  val scheme = MaterialTheme.colorScheme
  // Away, with nothing that was ever said, there's nothing to show.
  if (bridge.facts.isEmpty() && isOld) return
  Column(Modifier.fillMaxWidth().background(scheme.surfaceContainer, RoundedCornerShape(28.dp)).padding(horizontal = 20.dp, vertical = 14.dp)) {
    if (bridge.facts.isEmpty()) {
      Text(
        stringResource(R.string.home_no_facts, bridge.computer?.name.orEmpty()),
        Modifier.padding(vertical = 6.dp),
        color = scheme.onSurfaceVariant,
        style = MaterialTheme.typography.bodyLarge,
      )
    }
    AnimatedVisibility(isOld, enter = expandVertically(Motion.grow) + fadeIn(Motion.fade), exit = shrinkVertically(Motion.grow) + fadeOut(Motion.fade)) {
      Text(stringResource(R.string.home_last_known), Modifier.padding(bottom = 4.dp), color = scheme.onSurfaceVariant, style = MaterialTheme.typography.labelLarge)
    }
    for (fact in bridge.facts) One(fact, isOld)
  }
}

/**
 * One thing about the computer: its name, and what it is beside it, or below it when the text is
 * large. A few have a thick line for how full they are. The names aren't in the live colour: they
 * can't be pressed, and they aren't live.
 */
@Composable
private fun One(fact: Fact, isOld: Boolean) {
  val scheme = MaterialTheme.colorScheme
  val ink by animateColorAsState(if (isOld) scheme.onSurfaceVariant else scheme.onSurface, Motion.tint, label = "ink")
  val line by animateColorAsState(if (isOld) scheme.outline else scheme.primary, Motion.tint, label = "line")
  val name = @Composable { room: Modifier ->
    Text(
      stringResource(
        when (fact.kind) {
          FactKind.Os -> R.string.fact_os
          FactKind.Model -> R.string.fact_model
          FactKind.Chip -> R.string.fact_chip
          FactKind.Memory -> R.string.fact_memory
          FactKind.Disk -> R.string.fact_disk
          FactKind.Battery -> R.string.fact_battery
          FactKind.Uptime -> R.string.fact_uptime
          FactKind.Network -> R.string.fact_network
          FactKind.Address -> R.string.fact_address
          FactKind.Link -> R.string.fact_link
          FactKind.Version -> R.string.app_name
        },
      ),
      room,
      color = scheme.onSurfaceVariant,
      style = MaterialTheme.typography.bodyMedium,
    )
  }
  val value = @Composable {
    Text(fact.value, color = ink, style = MaterialTheme.typography.bodyLarge)
    fact.share?.let { ThickLine(it, Modifier.padding(top = 6.dp, bottom = 4.dp), colour = line) }
  }
  // Read as one thing: "Memory, 9.2 GB of 16 GB".
  val all = Modifier.fillMaxWidth().semantics(mergeDescendants = true) {}.padding(vertical = 6.dp)
  if (isTextLarge(1.6f)) {
    Column(all) {
      name(Modifier)
      value()
    }
  } else {
    Row(all, Arrangement.spacedBy(12.dp)) {
      name(Modifier.padding(top = 2.dp).width(84.dp * LocalDensity.current.fontScale.coerceAtLeast(1f)))
      Column(Modifier.weight(1f)) { value() }
    }
  }
}
