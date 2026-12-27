package com.nascent.syncbridge.home

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.animateContentSize
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Fact
import com.nascent.syncbridge.link.FactKind
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.settings.Need
import com.nascent.syncbridge.settings.Permissions
import com.nascent.syncbridge.settings.why
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.LAPTOP_HEIGHT
import com.nascent.syncbridge.ui.LAPTOP_WIDTH
import com.nascent.syncbridge.ui.Label
import com.nascent.syncbridge.ui.Laptop
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.OutlineButton
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.RoundButton
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.isTextLarge
import com.nascent.syncbridge.ui.theme.DarkLook
import com.nascent.syncbridge.ui.theme.LightLook
import com.nascent.syncbridge.ui.theme.Lilac
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.Night
import com.nascent.syncbridge.ui.theme.Violet
import com.nascent.syncbridge.ui.theme.VioletDark
import com.nascent.syncbridge.ui.theme.VioletDeep
import com.nascent.syncbridge.ui.theme.isMaterial
import kotlinx.coroutines.delay

/** How much lower the header is on the left than on the right, as a share of the width. */
private const val SLANT = .17f

/** How thick the stripe along the header is, and how far below the header. */
private val STRIPE = 7.dp

/** A header taller than this share of the page doesn't stay in place, or nothing would be left to scroll. */
private const val TOO_TALL = .6f

/**
 * Home is a page about the computer, in the manner of fastfetch: its drawing, its name and how
 * things stand, then what it says about itself in two columns, and the app's colours in a row at
 * the end. The header's colour says whether the computer is there: violet while it is, grey when
 * it's away. It's as tall as what's in it, so a long name or large text can't run out of the
 * colour, and the page slides away under its edge.
 */
@Composable
fun HomeTab(
  bridge: Bridge,
  reach: Reach,
  permissions: Permissions,
  /** Leads to everything that isn't allowed yet. */
  onMissing: () -> Unit,
  onSettings: () -> Unit,
  onDisconnect: () -> Unit,
) {
  if (isMaterial) return MaterialHome(bridge, reach, permissions, onMissing, onSettings, onDisconnect)
  val isAway = reach == Reach.Away
  val scroll = rememberScrollState()
  var headerHeight by remember { mutableIntStateOf(0) }
  Layout({
    Column(Modifier.fillMaxSize().verticalScroll(scroll)) {
      // Room for the header, which lies on top. It's always measured first.
      Box(Modifier.layout { _, room -> layout(room.maxWidth, headerHeight) {} })
      AnimatedContent(
        isAway,
        transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) using SizeTransform(clip = false) { _, _ -> Motion.grow } },
        label = "page",
      ) { away ->
        Column(Modifier.fillMaxWidth().padding(start = 24.dp, end = 24.dp, top = 24.dp, bottom = 20.dp)) {
          if (away) TryAgain(bridge)
          NotAllowedYet(permissions, bridge.computer?.name.orEmpty(), onMissing)
          Facts(bridge, isOld = away)
        }
      }
    }
    Header(bridge, reach, onSettings, onDisconnect)
  }) { (page, header), room ->
    val top = header.measure(room.copy(minWidth = room.maxWidth, minHeight = 0, maxHeight = Constraints.Infinity))
    headerHeight = top.height
    val below = page.measure(room)
    layout(room.maxWidth, room.maxHeight) {
      below.place(0, 0)
      top.place(0, if (top.height > room.maxHeight * TOO_TALL) -scroll.value else 0)
    }
  }
}

/** The computer, its name, how things stand, and what can be done about that. */
@Composable
private fun Header(bridge: Bridge, reach: Reach, onSettings: () -> Unit, onDisconnect: () -> Unit) {
  val look = LocalLook.current
  val isAway = reach == Reach.Away
  val name = bridge.computer?.name.orEmpty()
  val top = WindowInsets.statusBars.asPaddingValues().calculateTopPadding()
  val ground by animateColorAsState(if (isAway) look.grey else look.fill, Motion.tint, label = "ground")
  val ink = if (isAway) look.greyText else look.onFill
  // Counts the minutes, so "for 5 min" stays true while the screen is open.
  var now by remember { mutableLongStateOf(System.currentTimeMillis()) }
  LaunchedEffect(Unit) {
    while (true) {
      delay(20_000)
      now = System.currentTimeMillis()
    }
  }

  Box(Modifier.fillMaxWidth().drawBehind { ground(ground, look.soft) }.animateContentSize(Motion.grow)) {
    val drawing = @Composable {
      val lit by animateFloatAsState(if (reach == Reach.Here) 1f else 0f, Motion.connect, label = "lit")
      val near by animateFloatAsState(if (isAway) 0f else 1f, Motion.light, label = "near")
      // On violet, the computer is drawn in the colours it has in the dark.
      CompositionLocalProvider(LocalLook provides if (isAway) LightLook else DarkLook) {
        Laptop(Modifier.padding(top = 6.dp).size(124.dp, (124f * LAPTOP_HEIGHT / LAPTOP_WIDTH).dp), lit = { lit }, near = { near })
      }
    }
    val words = @Composable {
      Text(
        if (isAway) stringResource(R.string.is_away, name) else name,
        Modifier.semantics { heading() },
        color = ink,
        maxLines = 5,
        overflow = TextOverflow.Ellipsis,
        style = MaterialTheme.typography.headlineSmall,
      )
      Box(Modifier.padding(top = 6.dp, bottom = 8.dp).widthIn(max = 150.dp).fillMaxWidth().height(2.dp).background(ink.copy(alpha = .35f)))
      Text(
        if (reach == Reach.Reconnecting) stringResource(R.string.looking_for, name) else reach.inWords(),
        color = ink,
        fontWeight = FontWeight.Medium,
        style = MaterialTheme.typography.bodyLarge,
      )
      val since = if (isAway) bridge.lastHere else bridge.hereSince
      if (since != null && reach != Reach.Reconnecting) {
        Text(howLong(now - since, isAway), color = ink.copy(alpha = .85f), style = MaterialTheme.typography.bodySmall)
      }
    }
    val room = Modifier.fillMaxWidth().padding(start = 28.dp, end = 20.dp, top = top + 30.dp, bottom = 56.dp)
    Column(room, Arrangement.spacedBy(16.dp)) {
      if (isTextLarge(1.3f)) {
        drawing()
        Column { words() }
      } else {
        Row(horizontalArrangement = Arrangement.spacedBy(18.dp)) {
          drawing()
          Column(Modifier.weight(1f).padding(end = 34.dp)) { words() }
        }
      }
      // Always there, with a line to itself, and far from anything else that can be touched. It asks first.
      OutlineButton(
        stringResource(R.string.disconnect),
        Icons.Close,
        ink,
        stringResource(R.string.disconnect_label, name),
        onClick = onDisconnect,
      )
    }
    RoundButton(
      Icons.Settings,
      stringResource(R.string.to_settings, name),
      48.dp,
      Color.Transparent,
      ink,
      Modifier.align(Alignment.TopEnd).padding(end = 12.dp, top = top + 4.dp),
      iconSize = 24.dp,
      onClick = onSettings,
    )
  }
}

/** The slanted ground of the header, and the stripe along it, which lies just below the header's own room. */
private fun DrawScope.ground(colour: Color, stripe: Color) {
  val left = size.height
  val right = left - size.width * SLANT
  fun slab(from: Float, to: Float) = Path().apply {
    moveTo(0f, if (from == 0f) 0f else left + from)
    lineTo(size.width, if (from == 0f) 0f else right + from)
    lineTo(size.width, right + to)
    lineTo(0f, left + to)
    close()
  }
  drawPath(slab(0f, 0f), colour)
  drawPath(slab(STRIPE.toPx(), 2 * STRIPE.toPx()), stripe)
}

/** The one thing that can be done while the computer is away, where the thumb is. */
@Composable
private fun TryAgain(bridge: Bridge) {
  PillButton(stringResource(R.string.try_again), Modifier.fillMaxWidth(), onClick = bridge::tryAgain)
  Text(
    stringResource(R.string.nothing_kept),
    Modifier.fillMaxWidth().padding(top = 8.dp, bottom = 20.dp),
    color = LocalLook.current.quiet,
    style = MaterialTheme.typography.bodySmall,
    textAlign = TextAlign.Center,
  )
}

/**
 * What stands in the way of something that's switched on: the most important thing with its one
 * button, and how many more there are. It's only there while something is, and says what the
 * Permissions page says, because both read the same.
 */
@Composable
private fun NotAllowedYet(permissions: Permissions, name: String, onMore: () -> Unit) {
  val look = LocalLook.current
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
    Column(Modifier.padding(bottom = 24.dp).fillMaxWidth().background(look.soft, RoundedCornerShape(24.dp)).padding(16.dp)) {
      if (isFile) {
        // This sentence names what's missing by itself.
        Text(stringResource(R.string.missing_notices, name), style = MaterialTheme.typography.bodyLarge)
      } else {
        // The others are said as on the Permissions page: what it's called, and why.
        Text(stringResource(first.need.title), fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
        Label(permissions.why(first.need, name), Modifier.padding(top = 2.dp))
      }
      PillButton(
        stringResource(if (isFile) R.string.allow else first.button ?: R.string.allow),
        Modifier.padding(top = 12.dp),
        height = 48.dp,
      ) { permissions.allow(first.need) }
      val more = missing.size - 1
      if (more > 0) {
        Row(
          Modifier.padding(top = 4.dp).clip(CircleShape).clickable(role = Role.Button, onClick = onMore).heightIn(min = 48.dp).padding(end = 8.dp),
          Arrangement.spacedBy(4.dp),
          Alignment.CenterVertically,
        ) {
          Text(pluralStringResource(R.plurals.and_more, more, more), color = look.accent, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
          Icon(Icons.Caret, null, Modifier.size(16.dp), look.accent)
        }
      }
    }
  }
}

/** What the computer says about itself, or said when it was last here if that [isOld], and the app's colours. */
@Composable
private fun Facts(bridge: Bridge, isOld: Boolean) {
  val look = LocalLook.current
  if (bridge.facts.isEmpty() && !isOld) {
    Text(stringResource(R.string.home_no_facts, bridge.computer?.name.orEmpty()), color = look.quiet, style = MaterialTheme.typography.bodyLarge)
  }
  if (bridge.facts.isNotEmpty() && isOld) Label(stringResource(R.string.home_last_known), Modifier.padding(bottom = 8.dp))
  for (fact in bridge.facts) About(fact, isOld)
  // The app's colours in a row, as fastfetch ends with the terminal's.
  Row(Modifier.padding(top = 14.dp).alpha(if (isOld) .45f else 1f), Arrangement.spacedBy(6.dp)) {
    for (colour in listOf(Night, VioletDark, VioletDeep, Violet, Lilac, look.soft)) {
      Box(Modifier.size(22.dp).background(colour, RoundedCornerShape(7.dp)))
    }
  }
}

/**
 * One thing about the computer: its name, and what it is beside it, or below it when the text is
 * large. A few have a thin bar. The names aren't violet: they can't be pressed, and they aren't live.
 */
@Composable
private fun About(fact: Fact, isOld: Boolean) {
  val look = LocalLook.current
  val ink = if (isOld) look.quiet else look.text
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
      color = look.quiet,
      fontWeight = FontWeight.Medium,
      style = MaterialTheme.typography.bodyLarge,
    )
  }
  val value = @Composable {
    Text(fact.value, color = ink, style = MaterialTheme.typography.bodyLarge)
    fact.share?.let { share ->
      Box(Modifier.padding(top = 3.dp, bottom = 5.dp).widthIn(max = 150.dp).fillMaxWidth().height(3.dp).background(look.soft, CircleShape)) {
        Box(Modifier.fillMaxWidth(share.coerceIn(0f, 1f)).height(3.dp).background(if (isOld) look.bodyAway else look.accent, CircleShape))
      }
    }
  }
  // Read as one thing: "Memory, 9.2 GB of 16 GB".
  val line = Modifier.fillMaxWidth().semantics(mergeDescendants = true) {}
  if (isTextLarge(1.6f)) {
    Column(line.padding(bottom = 12.dp)) {
      name(Modifier)
      value()
    }
  } else {
    Row(line.heightIn(min = 32.dp), Arrangement.spacedBy(8.dp)) {
      name(Modifier.width(92.dp * LocalDensity.current.fontScale.coerceAtLeast(1f)))
      Column(Modifier.weight(1f)) { value() }
    }
  }
}

/** "for 2 h 14 min" while connected, or "last here 12 min ago" when away. */
@Composable
internal fun howLong(span: Long, isAway: Boolean): String {
  val minutes = (span / 60_000).toInt()
  val (hours, rest) = minutes / 60 to minutes % 60
  return when {
    minutes < 1 -> stringResource(if (isAway) R.string.home_last_now else R.string.home_for_now)
    hours < 1 -> stringResource(if (isAway) R.string.home_last_m else R.string.home_for_m, minutes)
    else -> stringResource(if (isAway) R.string.home_last_hm else R.string.home_for_hm, hours, rest)
  }
}
