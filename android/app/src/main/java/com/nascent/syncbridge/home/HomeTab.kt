package com.nascent.syncbridge.home

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Fact
import com.nascent.syncbridge.link.FactKind
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.LAPTOP_HEIGHT
import com.nascent.syncbridge.ui.LAPTOP_WIDTH
import com.nascent.syncbridge.ui.Laptop
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.RoundButton
import com.nascent.syncbridge.ui.atStart
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.DarkLook
import com.nascent.syncbridge.ui.theme.LightLook
import com.nascent.syncbridge.ui.theme.Lilac
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.Night
import com.nascent.syncbridge.ui.theme.Violet
import com.nascent.syncbridge.ui.theme.VioletDark
import com.nascent.syncbridge.ui.theme.VioletDeep
import kotlinx.coroutines.delay

/** How tall the header is at its left side, under the clock. It's lower there than on the right. */
private val HEADER = 246.dp

/**
 * Home is a page about the computer, in the manner of fastfetch: its drawing on one side, its
 * name and how things stand on the other, then what it says about itself in two columns, and the
 * app's colours in a row at the end. The header's colour says whether the computer is there:
 * violet while it is, grey when it's away.
 */
@Composable
fun HomeTab(bridge: Bridge, reach: Reach, onSettings: () -> Unit, onDisconnect: () -> Unit) {
  val look = LocalLook.current
  val computer = bridge.computer
  val isAway = reach == Reach.Away
  val top = WindowInsets.statusBars.asPaddingValues().calculateTopPadding()
  val ground by animateColorAsState(if (isAway) look.grey else VioletDeep, spring(stiffness = 320f), label = "ground")
  val ink = if (isAway) look.greyText else Color.White
  // Counts the minutes, so "for 5 min" stays true while the screen is open.
  var now by remember { mutableLongStateOf(System.currentTimeMillis()) }
  LaunchedEffect(Unit) {
    while (true) {
      delay(20_000)
      now = System.currentTimeMillis()
    }
  }

  Box(Modifier.fillMaxSize()) {
    Canvas(Modifier.fillMaxSize()) {
      val left = (top + HEADER).toPx()
      val right = left - size.width * .17f
      val stripe = 7.dp.toPx()
      drawPath(
        Path().apply {
          lineTo(size.width, 0f)
          lineTo(size.width, right)
          lineTo(0f, left)
          close()
        },
        ground,
      )
      drawPath(
        Path().apply {
          moveTo(0f, left + stripe)
          lineTo(size.width, right + stripe)
          lineTo(size.width, right + 2 * stripe)
          lineTo(0f, left + 2 * stripe)
          close()
        },
        look.soft,
      )
    }

    Box(Modifier.fillMaxWidth().padding(top = top)) {
      RoundButton(
        Icons.Settings,
        stringResource(R.string.to_settings, computer?.name.orEmpty()),
        48.dp,
        Color.Transparent,
        ink,
        Modifier.align(Alignment.TopEnd).padding(end = 12.dp, top = 4.dp),
        onClick = onSettings,
      )
      Row(Modifier.fillMaxWidth().padding(start = 28.dp, end = 20.dp, top = 30.dp), Arrangement.spacedBy(18.dp)) {
        val lit by animateFloatAsState(if (reach == Reach.Here) 1f else 0f, Motion.connect, label = "lit")
        val near by animateFloatAsState(if (isAway) 0f else 1f, Motion.fade, label = "near")
        // On violet, the computer is drawn in the colours it has in the dark.
        CompositionLocalProvider(LocalLook provides if (isAway) LightLook else DarkLook) {
          Laptop(Modifier.padding(top = 6.dp).size(124.dp, (124f * LAPTOP_HEIGHT / LAPTOP_WIDTH).dp), lit = { lit }, near = { near })
        }
        Column(Modifier.weight(1f).padding(end = 34.dp)) {
          Text(computer?.name.orEmpty(), color = ink, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.headlineSmall.copy(fontSize = 22.sp))
          // The rule under the name, as under the first line of fastfetch.
          Box(Modifier.padding(top = 6.dp, bottom = 8.dp).size(150.dp, 2.dp).background(ink.copy(alpha = .35f)))
          Text(reach.inWords(), color = ink, fontWeight = FontWeight.Medium, maxLines = 2, style = MaterialTheme.typography.bodyLarge)
          val since = if (isAway) bridge.lastHere else bridge.hereSince
          if (since != null && reach != Reach.Reconnecting) {
            Text(howLong(now - since, isAway), color = ink.copy(alpha = .78f), style = MaterialTheme.typography.bodySmall)
          }
          Row(Modifier.padding(top = 10.dp), Arrangement.spacedBy(6.dp)) {
            if (isAway) {
              PillButton(stringResource(R.string.try_again), colour = Night, height = 36.dp, style = MaterialTheme.typography.bodySmall, onClick = bridge::tryAgain)
            }
            PillButton(
              stringResource(R.string.disconnect),
              colour = ink.copy(alpha = .14f),
              textColour = ink,
              height = 36.dp,
              style = MaterialTheme.typography.bodySmall,
              onClick = onDisconnect,
            )
          }
        }
      }
    }

    Column(
      Modifier
        .fillMaxSize()
        .padding(top = top + HEADER + 24.dp)
        .verticalScroll(rememberScrollState())
        .padding(horizontal = 24.dp)
        .padding(bottom = 16.dp)
        // What's known about a computer that's away is only what was true when it left.
        .alpha(if (isAway) .45f else 1f),
    ) {
      for (fact in bridge.facts) Line(fact)
      if (bridge.facts.isEmpty()) {
        Text(
          stringResource(R.string.home_no_facts, computer.atStart()),
          Modifier.padding(bottom = 6.dp),
          color = look.text.copy(alpha = .7f),
          style = MaterialTheme.typography.bodyLarge,
        )
      }
      // The app's colours in a row, as fastfetch ends with the terminal's.
      Row(Modifier.padding(top = 14.dp), Arrangement.spacedBy(6.dp)) {
        for (colour in listOf(Night, VioletDark, VioletDeep, Violet, Lilac, look.soft)) {
          Box(Modifier.size(22.dp).background(colour, RoundedCornerShape(7.dp)))
        }
      }
    }
  }
}

/** One thing about the computer: its name in violet, and what it is beside it. A few have a thin bar. */
@Composable
private fun Line(fact: Fact) {
  val look = LocalLook.current
  Row(Modifier.fillMaxWidth().heightIn(min = 32.dp)) {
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
      Modifier.width(100.dp),
      color = look.accent,
      fontWeight = FontWeight.Medium,
      maxLines = 1,
      style = MaterialTheme.typography.bodyLarge,
    )
    Column(Modifier.weight(1f)) {
      Text(fact.value, style = MaterialTheme.typography.bodyLarge)
      fact.share?.let { share ->
        Box(Modifier.padding(top = 3.dp, bottom = 5.dp).width(150.dp).height(3.dp).background(look.soft, CircleShape)) {
          Box(Modifier.fillMaxWidth(share.coerceIn(0f, 1f)).height(3.dp).background(look.accent, CircleShape))
        }
      }
    }
  }
}

/** "for 2 h 14 min" while connected, or "last here 12 min ago" when away. */
@Composable
private fun howLong(span: Long, isAway: Boolean): String {
  val minutes = (span / 60_000).toInt()
  val (hours, rest) = minutes / 60 to minutes % 60
  return when {
    minutes < 1 -> stringResource(if (isAway) R.string.home_last_now else R.string.home_for_now)
    hours < 1 -> stringResource(if (isAway) R.string.home_last_m else R.string.home_for_m, minutes)
    else -> stringResource(if (isAway) R.string.home_last_hm else R.string.home_for_hm, hours, rest)
  }
}
