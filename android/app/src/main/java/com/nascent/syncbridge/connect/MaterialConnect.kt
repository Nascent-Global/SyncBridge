package com.nascent.syncbridge.connect

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.TextAutoSize
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.hideFromAccessibility
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.Scene
import com.nascent.syncbridge.files.readable
import com.nascent.syncbridge.link.Comparing
import com.nascent.syncbridge.link.Computer
import com.nascent.syncbridge.link.Problem
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.ui.AppName
import com.nascent.syncbridge.ui.Detail
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.FlatLaptop
import com.nascent.syncbridge.ui.Form
import com.nascent.syncbridge.ui.Group
import com.nascent.syncbridge.ui.Heading
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.InPlainSight
import com.nascent.syncbridge.ui.Line
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.OFF
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.Shaped
import com.nascent.syncbridge.ui.SoftButton
import com.nascent.syncbridge.ui.SoftSquare
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.nightLook
import kotlin.math.max
import kotlin.math.roundToInt

// Connecting in the Material theme. Which screen shows when is decided in Stage.kt, for both
// themes. Here is how each one looks: the computer in a shape that says how far things are, and
// the words and buttons under it.

/** How the computer is drawn: not found yet, found, or connected. */
internal enum class Drawn { Outline, Dark, Lit }

/** How much room the computer has: nearly all of it, a little on top of a list, what the number under it leaves, or what a sheet leaves. */
internal enum class Room { Big, Small, WithNumber, AboveSheet }

/** How the computer stands on one of the connecting screens. */
internal data class Stand(
  val form: Form,
  /** Its shape turns slowly. Only while the phone is looking. */
  val turns: Boolean,
  val drawn: Drawn,
  val room: Room,
) {
  /** A computer that's found has the computer's colour behind it. Before that, the ground is plain. */
  val isFound get() = drawn != Drawn.Outline
}

internal fun Scene.stand() = when (this) {
  // Nothing is looked for yet, or may be.
  Scene.MayLook -> Stand(Form.Cookie6, turns = false, Drawn.Outline, Room.Big)
  Scene.CannotLook -> Stand(Form.Square, turns = false, Drawn.Outline, Room.Big)
  Scene.Looking -> Stand(Form.Cookie6, turns = true, Drawn.Outline, Room.Big)
  Scene.Found -> Stand(Form.Cookie9, turns = false, Drawn.Dark, Room.Big)
  // Several are here, and none of them is the one yet.
  Scene.Choose -> Stand(Form.Cookie6, turns = false, Drawn.Outline, Room.Small)
  // At rest: nothing was found, or it didn't work.
  Scene.NothingHere, Scene.Failed, Scene.Left -> Stand(Form.Square, turns = false, Drawn.Outline, Room.Small)
  Scene.SameNumber -> Stand(Form.Cookie9, turns = false, Drawn.Dark, Room.WithNumber)
  Scene.Connected -> Stand(Form.Cookie9, turns = false, Drawn.Lit, Room.AboveSheet)
}

/** How large the computer's shape is, where its middle is from the top, and where the words under it start. All in dp. */
internal data class Place(val size: Float, val middle: Float, val under: Float)

/** The app's name on top takes this much, under the status bar. */
private const val NAME_ROOM = 48f

/** What the scan button and the room around it take at the bottom, above the bar for going back. */
private const val SCAN_AND_BAR = 184f

/** What a name, a sentence and a button under the big shape take. */
private const val WORDS = 150f

/** What stands under the computer while it shows the number: the dots, the number, a heading of one line and a sentence of two, and the room between them. */
internal const val UNDER_NUMBER = 248f

/** What "Don't connect" and the room around it take at the bottom, with the bar for going back. */
internal const val WAY_OUT_AND_BAR = 112f

/** How much of its shape's width the computer takes, and while it shows the number, when it's the thing to look at. */
private const val LAPTOP_SHARE = .57f
private const val SHOWING_SHARE = .7f

/** The number as it's written: in two halves, with a space between them that never breaks a line. */
internal fun inTwo(number: String) = "${number.take(3)}\u00A0${number.drop(3)}"

/**
 * Where the computer goes on a screen that's [height] high, with [top] taken by the status bar. A
 * low screen gets a smaller shape, so the words and the buttons keep their room. The big shape and
 * its words stand in the middle of what's free between the app's name and the scan button.
 */
internal fun Room.place(height: Float, top: Float): Place = when (this) {
  Room.Big -> {
    val free = height - top - NAME_ROOM - 16f - SCAN_AND_BAR
    val size = (free - 24f - WORDS).coerceIn(132f, 232f)
    val spare = max(0f, free - size - 24f - WORDS) / 2
    val middle = top + NAME_ROOM + 16f + spare + size / 2
    Place(size, middle, middle + size / 2 + 24f)
  }
  Room.Small -> {
    val size = (height * .18f).coerceIn(96f, 132f)
    val middle = top + NAME_ROOM + 8f + size / 2
    Place(size, middle, middle + size / 2 + 20f)
  }
  // 200 where there's room for it. A low screen gets a smaller one, so that what's under it fits.
  Room.WithNumber -> {
    val size = (height - top - NAME_ROOM - 8f - UNDER_NUMBER - WAY_OUT_AND_BAR).coerceIn(112f, 200f)
    val middle = top + NAME_ROOM + 8f + size / 2
    Place(size, middle, middle + size / 2 + 12f)
  }
  Room.AboveSheet -> {
    val size = (height * .24f).coerceIn(112f, 184f)
    val middle = top + NAME_ROOM + 12f + size / 2
    Place(size, middle, middle + size / 2 + 16f)
  }
}

@Composable
private fun statusTop() = WindowInsets.statusBars.asPaddingValues().calculateTopPadding().value

/**
 * The computer on the connecting screens, drawn once. Its shape turns into the next one as things
 * go on, and it moves to where the next screen has it, while the words around it fade. The shape
 * turns only while the phone is looking, and stands still when nothing should move. While it asks
 * its person, its screen shows the [number] too, so the drawing says where the answer is given.
 */
@Composable
internal fun MaterialComputer(scene: Scene, isHere: Boolean, height: Dp, number: String?) {
  val scheme = MaterialTheme.colorScheme
  val shows = scene == Scene.SameNumber
  val share by animateFloatAsState(if (shows) SHOWING_SHARE else LAPTOP_SHARE, Motion.travel, label = "share")
  val showing by animateFloatAsState(if (shows) 1f else 0f, Motion.fade, label = "showing")
  // Kept, so that it stays while it fades out.
  var last by remember { mutableStateOf(number) }
  if (number != null) last = number
  val stand = scene.stand()
  val place = stand.room.place(height.value, statusTop())
  val size by animateFloatAsState(place.size, Motion.travel, label = "size")
  val middle by animateFloatAsState(place.middle, Motion.travel, label = "middle")
  // When nothing should move, it doesn't travel: it fades in at its new place.
  val arrived = remember(place) { Animatable(if (Motion.isStill) 0f else 1f) }
  LaunchedEffect(arrived) { arrived.animateTo(1f, Motion.fade) }

  // Slowly round while looking. After that it comes to rest upright, the short way.
  val turn = remember { Animatable(0f) }
  LaunchedEffect(stand.turns) {
    if (Motion.isStill) {
      // A little askew, so that looking still looks different from resting.
      turn.snapTo(if (stand.turns) 12f else 0f)
    } else if (stand.turns) {
      while (true) turn.animateTo(turn.value + 360f, tween(40_000, easing = LinearEasing))
    } else {
      turn.animateTo((turn.value / 90f).roundToInt() * 90f, Motion.morph)
    }
  }

  val lit by animateFloatAsState(if (stand.drawn == Drawn.Lit && isHere) 1f else 0f, Motion.connect, label = "lit")
  Box(Modifier.fillMaxSize().clearAndSetSemantics { hideFromAccessibility() }) {
    Shaped(
      stand.form,
      if (stand.isFound) scheme.primaryContainer else scheme.surfaceContainer,
      Modifier.align(Alignment.TopCenter).offset(y = (middle - size / 2).dp).size(size.dp).alpha(arrived.value.coerceIn(0f, 1f)),
      turn = { turn.value },
    ) {
      AnimatedContent(stand.isFound, transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) }, label = "found") { isFound ->
        if (isFound) {
          Box {
            FlatLaptop((size * share).dp, screen = lerp(scheme.surface, scheme.primary, lit), lit = lit)
            if (showing > .01f) OnItsScreen((size * share).dp, last.orEmpty(), showing)
          }
        } else {
          FlatLaptop((size * LAPTOP_SHARE).dp, body = scheme.outline, isOutline = true)
        }
      }
    }
  }
}

/**
 * What the computer's screen shows while it asks its person: the same number, and the button that's
 * clicked there. [width] is the laptop's, whose screen is 76 by 48 of its 120. It's a drawing, so it
 * keeps its size when the phone's text is set larger.
 */
@Composable
private fun OnItsScreen(width: Dp, number: String, alpha: Float) {
  val scheme = MaterialTheme.colorScheme
  val unit = width / 120f
  val (size, line) = with(LocalDensity.current) { (unit * 13f).toSp() to (unit * 15f).toSp() }
  Column(
    Modifier.offset(unit * 22f, unit * 10f).size(unit * 76f, unit * 48f).alpha(alpha),
    Arrangement.spacedBy(unit * 5f, Alignment.CenterVertically),
    Alignment.CenterHorizontally,
  ) {
    BasicText(
      inTwo(number),
      style = MaterialTheme.typography.labelLarge.copy(color = scheme.onSurface, fontSize = size, lineHeight = line, fontFeatureSettings = "tnum"),
      maxLines = 1,
      softWrap = false,
    )
    Box(Modifier.size(unit * 34f, unit * 9f).background(scheme.primary, CircleShape))
  }
}

/**
 * The part of a connecting screen under the computer's shape. It starts where the shape of [scene]
 * ends, and scrolls when large text doesn't fit. [bottom] is what must stay free under it.
 */
@Composable
private fun Below(scene: Scene, bottom: Dp = 24.dp, content: @Composable ColumnScope.() -> Unit) = BoxWithConstraints(Modifier.fillMaxSize()) {
  val under = scene.stand().room.place(maxHeight.value, statusTop()).under
  Column(Modifier.fillMaxSize()) {
    Spacer(Modifier.height(under.dp))
    Column(
      Modifier.fillMaxSize().navigationBarsPadding().padding(bottom = bottom).verticalScroll(rememberScrollState()).padding(horizontal = 24.dp),
      horizontalAlignment = Alignment.CenterHorizontally,
      content = content,
    )
  }
}

@Composable
internal fun MaterialLooking() = Below(Scene.Looking, SCAN_ROOM) {
  Heading(stringResource(R.string.looking))
  Detail(stringResource(R.string.looking_detail), Modifier.padding(top = 4.dp))
}

@Composable
internal fun MaterialFound(computer: Computer, isAsked: Boolean, onConnect: () -> Unit) = Below(Scene.Found, SCAN_ROOM) {
  Text(
    computer.name,
    Modifier.semantics { heading() },
    maxLines = 2,
    overflow = TextOverflow.Ellipsis,
    style = MaterialTheme.typography.headlineLarge,
    textAlign = TextAlign.Center,
  )
  Detail(
    stringResource(if (isAsked) R.string.asking else R.string.right_here),
    Modifier.padding(top = 2.dp).semantics { liveRegion = LiveRegionMode.Polite },
  )
  PillButton(stringResource(R.string.connect), Modifier.padding(top = 20.dp).widthIn(min = 148.dp), isOn = !isAsked, onClick = onConnect)
}

/** Several computers nearby: a plain list, in one group. Until the one that was tapped answers, no other can be. */
@Composable
internal fun MaterialChoose(nearby: List<Computer>, asked: String?, onPick: (Computer) -> Unit) = Below(Scene.Choose, SCAN_ROOM) {
  val scheme = MaterialTheme.colorScheme
  Heading(stringResource(R.string.which_one))
  Detail(pluralStringResource(R.plurals.computers_here, nearby.size, nearby.size), Modifier.padding(top = 4.dp, bottom = 16.dp))
  Group {
    for (computer in nearby) {
      Line(
        computer.name,
        stringResource(
          when {
            computer.id == asked -> R.string.asking
            computer.isMac -> R.string.kind_mac
            else -> R.string.kind_linux
          },
        ),
        Modifier.alpha(if (asked == null || asked == computer.id) 1f else OFF).semantics { liveRegion = LiveRegionMode.Polite },
        touch = Modifier.clickable(enabled = asked == null, role = Role.Button) { onPick(computer) },
        front = {
          Shaped(Form.Cookie9, scheme.primaryContainer, Modifier.size(44.dp)) { FlatLaptop(26.dp, screen = scheme.surface, lit = 0f) }
        },
      ) {
        Icon(Icons.Caret, null, Modifier.size(20.dp), scheme.onSurfaceVariant)
      }
    }
  }
}

@Composable
internal fun MaterialNothingHere() = Below(Scene.NothingHere, SCAN_ROOM) {
  Heading(stringResource(R.string.nothing_here))
  Detail(stringResource(R.string.nothing_here_detail), Modifier.padding(top = 4.dp, bottom = 20.dp))
  Column(Modifier.widthIn(max = 330.dp), Arrangement.spacedBy(16.dp)) {
    ToCheck(Drawings.Laptop, stringResource(R.string.check_open))
    ToCheck(Icons.WiFi, stringResource(R.string.check_wifi))
  }
  Detail(stringResource(R.string.or_scan), Modifier.padding(top = 32.dp))
}

@Composable
private fun ToCheck(icon: ImageVector, text: String) {
  Row(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalAlignment = Alignment.CenterVertically) {
    SoftSquare(icon)
    Text(text, Modifier.weight(1f), style = MaterialTheme.typography.bodyLarge)
  }
}

/** Connecting didn't work: what happened, and what to do next. */
@Composable
internal fun MaterialFailed(problem: Problem, name: String?, onAgain: () -> Unit) = Below(Scene.Failed, SCAN_ROOM) {
  val (heading, detail) = problem.words()
  Heading(stringResource(heading, name?.let(::readable) ?: stringResource(R.string.your_computer).replaceFirstChar { it.uppercase() }), Modifier.widthIn(max = 300.dp))
  Detail(stringResource(detail, name?.let(::readable) ?: stringResource(R.string.your_computer)), Modifier.padding(top = 8.dp, bottom = 24.dp).widthIn(max = 320.dp))
  PillButton(stringResource(R.string.look_again), Modifier.widthIn(min = 148.dp), onClick = onAgain)
}

@Composable
internal fun MaterialLeft(name: String, onAgain: () -> Unit) = Below(Scene.Left, SCAN_ROOM) {
  Heading(stringResource(R.string.left, readable(name)), Modifier.widthIn(max = 300.dp))
  Detail(stringResource(R.string.left_detail), Modifier.padding(top = 8.dp, bottom = 24.dp).widthIn(max = 320.dp))
  PillButton(stringResource(R.string.look_again), Modifier.widthIn(min = 148.dp), onClick = onAgain)
}

/**
 * After the tap on a computer: what to do, which is to look at the computer. Its drawing above
 * shows the same number on its screen, the dots rise from the number here towards it, and they're
 * the one thing that goes on moving. The tap was this phone's yes, so the one button is the way
 * out, called what it does. It stays at the bottom, where the thumb is.
 */
@Composable
internal fun MaterialSameNumber(shown: Comparing, onNo: () -> Unit) = BoxWithConstraints(Modifier.fillMaxSize()) {
  val scheme = MaterialTheme.colorScheme
  val under = Scene.SameNumber.stand().room.place(maxHeight.value, statusTop()).under
  val digits = shown.number.toList().joinToString(" ")
  // No other app may draw over it: the computer's person goes by the number that's really here.
  InPlainSight()
  // The number's ground grows from its middle as it comes. When nothing should move, it's there.
  val grown = remember { Animatable(if (Motion.isStill) 1f else .6f) }
  LaunchedEffect(Unit) { grown.animateTo(1f, tween(200)) }
  Column(Modifier.fillMaxSize().navigationBarsPadding()) {
    Spacer(Modifier.height(under.dp))
    Column(Modifier.weight(1f).fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = 24.dp), horizontalAlignment = Alignment.CenterHorizontally) {
      Waiting(upward = true)
      Box(
        Modifier
          .padding(top = 12.dp)
          .graphicsLayer {
            scaleX = grown.value
            scaleY = grown.value
          }
          .background(scheme.surfaceContainer, RoundedCornerShape(28.dp))
          .padding(horizontal = 28.dp, vertical = 8.dp),
      ) {
        // As large as fits. It's never cut off and never on two lines: every digit counts.
        BasicText(
          inTwo(shown.number),
          // Read one digit at a time, so it can be compared by ear.
          Modifier.clearAndSetSemantics { contentDescription = digits },
          style = MaterialTheme.typography.displayLarge.copy(color = scheme.onSurface, fontFeatureSettings = "tnum", textAlign = TextAlign.Center),
          maxLines = 1,
          softWrap = false,
          autoSize = TextAutoSize.StepBased(minFontSize = 12.sp, maxFontSize = 57.sp, stepSize = 1.sp),
        )
      }
      // One thing for a screen reader, said when it comes up: what to do, with the number in it.
      Column(
        Modifier.semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite },
        horizontalAlignment = Alignment.CenterHorizontally,
      ) {
        // A name in a sentence is never cut: it wraps.
        Heading(stringResource(R.string.look_at, readable(shown.name)), Modifier.padding(top = 20.dp))
        val spoken = stringResource(R.string.look_at_detail, digits)
        Detail(stringResource(R.string.look_at_detail, inTwo(shown.number)), Modifier.padding(top = 4.dp).clearAndSetSemantics { contentDescription = spoken })
      }
    }
    SoftButton(stringResource(R.string.dont_connect), Modifier.padding(start = 24.dp, end = 24.dp, top = 8.dp, bottom = 24.dp).fillMaxWidth(), onClick = onNo)
  }
}

/** The moment it connects: the computer's name and how things stand, under its lit shape. */
@Composable
internal fun MaterialConnected(computer: Computer?, reach: Reach) = Below(Scene.Connected) {
  Text(
    computer?.name.orEmpty(),
    Modifier.semantics { heading() },
    maxLines = 2,
    overflow = TextOverflow.Ellipsis,
    style = MaterialTheme.typography.headlineLarge,
    textAlign = TextAlign.Center,
  )
  Detail(reach.inWords(), Modifier.padding(top = 2.dp))
}

/** The engine couldn't load or start. Nothing works then, so this is all there is to see. */
@Composable
internal fun MaterialCannotStart(onAgain: () -> Unit) {
  val scheme = MaterialTheme.colorScheme
  Box(Modifier.fillMaxSize().background(scheme.surface)) {
    Column(
      Modifier.fillMaxSize().verticalScroll(rememberScrollState()).statusBarsPadding().navigationBarsPadding().padding(start = 24.dp, end = 24.dp, top = 56.dp, bottom = 40.dp),
      Arrangement.Center,
      Alignment.CenterHorizontally,
    ) {
      // At rest, like a computer that wasn't found. It's this phone that it's about.
      Shaped(Form.Square, scheme.surfaceContainerHighest, Modifier.size(132.dp)) {
        Icon(Drawings.Phone, null, Modifier.size(64.dp), scheme.onSurfaceVariant)
      }
      Heading(stringResource(R.string.no_start), Modifier.padding(top = 24.dp))
      Detail(stringResource(R.string.no_start_detail), Modifier.padding(top = 8.dp))
      Detail(stringResource(R.string.received_stay), Modifier.padding(top = 8.dp, bottom = 24.dp))
      PillButton(stringResource(R.string.try_again), Modifier.widthIn(min = 200.dp), onClick = onAgain)
    }
    AppName(Modifier.align(Alignment.TopCenter).statusBarsPadding().padding(top = 12.dp))
  }
}

/**
 * The scan button: Material's large floating button, in the live colour. Open, it lies on the
 * scanning screen, which is always dark, and closes it.
 */
@Composable
internal fun MaterialScanButton(isScanning: Boolean, shown: () -> Float, open: () -> Float, modifier: Modifier, onClick: () -> Unit) {
  val scheme = MaterialTheme.colorScheme
  val night = nightLook
  val corners = RoundedCornerShape(28.dp)
  // The room is the classic button's, so both are in the same place.
  Box(modifier.size(98.dp), Alignment.Center) {
    Box(
      Modifier
        .size(96.dp)
        .graphicsLayer {
          alpha = shown().coerceIn(0f, 1f)
          translationY = Motion.aside(40.dp.toPx() * (1 - shown()))
          shadowElevation = 6.dp.toPx()
          shape = corners
          clip = true
        }
        .drawBehind { drawRect(lerp(scheme.primary, night.grey, open().coerceIn(0f, 1f))) }
        .clickable(role = Role.Button, onClick = onClick),
      Alignment.Center,
    ) {
      val ink by animateColorAsState(if (isScanning) night.greyText else scheme.onPrimary, Motion.tint, label = "ink")
      Icon(if (isScanning) Icons.Close else Icons.Scan, stringResource(if (isScanning) R.string.close else R.string.scan), Modifier.size(36.dp), ink)
    }
  }
}
