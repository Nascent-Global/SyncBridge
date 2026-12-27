package com.nascent.syncbridge.connect

import androidx.annotation.StringRes
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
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
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.files.readable
import com.nascent.syncbridge.link.Comparing
import com.nascent.syncbridge.link.Computer
import com.nascent.syncbridge.link.Problem
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.ui.AppName
import com.nascent.syncbridge.ui.Detail
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.Heading
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.InPlainSight
import com.nascent.syncbridge.ui.Laptop
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.OFF
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.Sheet
import com.nascent.syncbridge.ui.SheetQuestion
import com.nascent.syncbridge.ui.SoftButton
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.rememberInSight
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.isMaterial

/**
 * The part of a screen under the computer. It starts [from] this share of the height, and scrolls
 * when large text doesn't fit. [bottom] is what must stay free under it.
 */
@Composable
fun Under(from: Float, bottom: Dp = 24.dp, content: @Composable ColumnScope.() -> Unit) {
  Column(Modifier.fillMaxSize()) {
    Spacer(Modifier.fillMaxHeight(from))
    Column(
      Modifier
        .fillMaxSize()
        .navigationBarsPadding()
        .padding(bottom = bottom)
        .verticalScroll(rememberScrollState())
        .padding(horizontal = 26.dp),
      horizontalAlignment = Alignment.CenterHorizontally,
      content = content,
    )
  }
}

/** Room for the round scan button. */
val SCAN_ROOM = 160.dp

@Composable
fun Looking() = if (isMaterial) MaterialLooking() else Under(.575f, SCAN_ROOM) {
  Heading(stringResource(R.string.looking))
  Detail(stringResource(R.string.looking_detail), Modifier.padding(top = 6.dp))
}

/** One computer nearby gets the whole screen. Once it [isAsked], it can't be asked again until it answers. */
@Composable
fun Found(computer: Computer, isAsked: Boolean, onConnect: () -> Unit) = if (isMaterial) MaterialFound(computer, isAsked, onConnect) else Under(.575f, SCAN_ROOM) {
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
    Modifier.padding(top = 4.dp).semantics { liveRegion = LiveRegionMode.Polite },
  )
  PillButton(
    stringResource(R.string.connect),
    Modifier.padding(top = 20.dp).widthIn(min = 142.dp),
    colour = LocalLook.current.let { if (it.isDark) it.accent else it.body },
    textColour = LocalLook.current.front,
    isOn = !isAsked,
    onClick = onConnect,
  )
}

/**
 * Several computers nearby: a plain list. Tapping one asks it to connect, and both then show a
 * number to compare. [asked] is the one that was tapped. Until it answers, no other can be.
 */
@Composable
fun Choose(nearby: List<Computer>, asked: String?, onPick: (Computer) -> Unit) = if (isMaterial) MaterialChoose(nearby, asked, onPick) else Under(.3f, SCAN_ROOM) {
  val look = LocalLook.current
  Heading(stringResource(R.string.which_one))
  Detail(pluralStringResource(R.plurals.computers_here, nearby.size, nearby.size), Modifier.padding(top = 6.dp, bottom = 18.dp))
  for ((i, computer) in nearby.withIndex()) {
    if (i > 0) Box(Modifier.fillMaxWidth().height(1.5.dp).background(look.line))
    Row(
      Modifier
        .fillMaxWidth()
        .alpha(if (asked == null || asked == computer.id) 1f else OFF)
        .clickable(enabled = asked == null, role = Role.Button) { onPick(computer) }
        .heightIn(min = 88.dp)
        .padding(vertical = 10.dp),
      Arrangement.spacedBy(18.dp),
      Alignment.CenterVertically,
    ) {
      Laptop(Modifier.size(84.dp, 52.dp), lit = { 0f })
      Column(Modifier.weight(1f)) {
        Text(computer.name, maxLines = 2, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.labelLarge.copy(fontSize = 18.sp))
        Text(
          stringResource(
            when {
              computer.id == asked -> R.string.asking
              computer.isMac -> R.string.kind_mac
              else -> R.string.kind_linux
            },
          ),
          Modifier.semantics { liveRegion = LiveRegionMode.Polite },
          color = look.quiet,
          style = MaterialTheme.typography.bodySmall,
        )
      }
      Icon(Icons.Back, null, Modifier.size(20.dp).graphicsLayer { rotationZ = 180f }, look.text)
    }
  }
}

@Composable
fun NothingHere() = if (isMaterial) MaterialNothingHere() else Under(.32f, SCAN_ROOM) {
  Heading(stringResource(R.string.nothing_here))
  Detail(stringResource(R.string.nothing_here_detail), Modifier.padding(top = 6.dp, bottom = 26.dp))
  Column(Modifier.widthIn(max = 330.dp), Arrangement.spacedBy(20.dp)) {
    Check(Drawings.Laptop, stringResource(R.string.check_open))
    Check(Icons.WiFi, stringResource(R.string.check_wifi))
  }
  Detail(stringResource(R.string.or_scan), Modifier.padding(top = 40.dp))
}

/** What happened, and what to do next. Both can have the computer's name in them. */
internal fun Problem.words(): Pair<Int, Int> = when (this) {
  Problem.Declined -> R.string.failed_declined to R.string.failed_declined_detail
  Problem.NoAnswer -> R.string.failed_no_answer to R.string.failed_no_answer_detail
  Problem.BadCode -> R.string.failed_code to R.string.failed_code_detail
  Problem.Outside -> R.string.failed_other to R.string.failed_outside_detail
  Problem.Unreachable -> R.string.failed_unreachable to R.string.failed_unreachable_detail
  Problem.Other -> R.string.failed_other to R.string.failed_other_detail
}

/** The same for a sheet that has "That didn't connect" on top already. So "That didn't work" is left out. */
internal fun Problem.reasons(): List<Int> = words().toList() - R.string.failed_other

/**
 * Connecting to another computer didn't work, while this phone has one. That one stays, and this
 * says so. [name] is the other computer, if that's known.
 */
@Composable
fun StillPaired(problem: Problem, name: String?, paired: String, reach: Reach, onRead: () -> Unit) = Sheet(colour = LocalLook.current.raised, onDismiss = onRead) {
  val other = name?.let(::readable) ?: stringResource(R.string.that_computer)
  Heading(stringResource(R.string.failed_paired))
  for (words in problem.reasons()) {
    Detail(stringResource(words, other).replaceFirstChar { it.uppercase() }, Modifier.padding(top = 12.dp))
  }
  Detail(stringResource(if (reach == Reach.Here) R.string.still_connected else R.string.still_away, paired), Modifier.padding(top = 12.dp))
  PillButton(stringResource(R.string.ok), Modifier.padding(top = 24.dp).fillMaxWidth(), onClick = onRead)
}

/** Connecting didn't work: what happened, and what to do next. [name] is the computer it was tried with, if that's known. */
@Composable
fun Failed(problem: Problem, name: String?, onAgain: () -> Unit) = if (isMaterial) MaterialFailed(problem, name, onAgain) else Under(.32f, SCAN_ROOM) {
  val (heading, detail) = problem.words()
  Heading(stringResource(heading, name?.let(::readable) ?: stringResource(R.string.your_computer).replaceFirstChar { it.uppercase() }), Modifier.widthIn(max = 300.dp))
  Detail(stringResource(detail, name?.let(::readable) ?: stringResource(R.string.your_computer)), Modifier.padding(top = 8.dp, bottom = 24.dp).widthIn(max = 320.dp))
  PillButton(stringResource(R.string.look_again), Modifier.widthIn(min = 142.dp), onClick = onAgain)
}

/** The computer called [name] disconnected this phone. Said once, where connecting starts again. */
@Composable
fun Left(name: String, onAgain: () -> Unit) = if (isMaterial) MaterialLeft(name, onAgain) else Under(.32f, SCAN_ROOM) {
  Heading(stringResource(R.string.left, readable(name)), Modifier.widthIn(max = 300.dp))
  Detail(stringResource(R.string.left_detail), Modifier.padding(top = 8.dp, bottom = 24.dp).widthIn(max = 320.dp))
  PillButton(stringResource(R.string.look_again), Modifier.widthIn(min = 142.dp), onClick = onAgain)
}

@Composable
private fun Check(icon: ImageVector, text: String) {
  val look = LocalLook.current
  Row(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalAlignment = Alignment.CenterVertically) {
    Box(Modifier.size(44.dp).background(look.circle, CircleShape), Alignment.Center) {
      Icon(icon, null, Modifier.size(24.dp), look.accent)
    }
    Text(text, Modifier.weight(1f), style = MaterialTheme.typography.bodyLarge)
  }
}

@Composable
fun MayLook(onContinue: () -> Unit) = Question {
  Heading(stringResource(R.string.may_look))
  Detail(stringResource(R.string.may_look_detail), Modifier.padding(top = 12.dp, bottom = 28.dp))
  PillButton(stringResource(R.string.go_on), Modifier.fillMaxWidth(), onClick = onContinue)
}

@Composable
fun CannotLook(onSettings: () -> Unit) = Question {
  Heading(stringResource(R.string.cannot_look))
  Detail(stringResource(R.string.cannot_look_detail), Modifier.padding(top = 12.dp, bottom = 28.dp))
  PillButton(stringResource(R.string.open_settings), Modifier.fillMaxWidth(), onClick = onSettings)
}

@Composable
private fun Question(content: @Composable ColumnScope.() -> Unit) {
  Box(Modifier.fillMaxSize(), Alignment.BottomCenter) { Sheet(content = content) }
}

/** What's said under the number: a question, or what this phone waits for once it was answered with yes. */
internal data class UnderNumber(@param:StringRes val heading: Int, @param:StringRes val detail: Int, val canSayYes: Boolean)

internal fun underNumber(shown: Comparing) =
  if (shown.saidYes) UnderNumber(R.string.waiting_for, R.string.waiting_for_detail, canSayYes = false)
  else UnderNumber(R.string.same_number, R.string.same_number_detail, canSayYes = true)

/**
 * The number that the computer shows too, if it's really the one that's asking. [shown] has the
 * name that this computer gave itself, never the one of a computer that happens to be nearby.
 *
 * A yes shows at once that it was taken and what it waits for. The number stays, because it still
 * has to be compared on the computer, and "No" stays as the way out.
 */
@Composable
fun SameNumber(shown: Comparing, onAnswer: (Boolean) -> Unit) = if (isMaterial) MaterialSameNumber(shown, onAnswer) else Under(.385f) {
  val number = "${shown.number.take(3)} ${shown.number.drop(3)}"
  InPlainSight()
  // It can come up by itself, under a finger that was on its way to something else. Nobody has
  // compared anything that soon, so such a yes doesn't count.
  val isInSight = rememberInSight(shown.number)
  // As large as fits. It's never cut off and never on two lines: every digit counts.
  BasicText(
    number,
    // Read one digit at a time, so it can be compared by ear.
    Modifier.fillMaxWidth().clearAndSetSemantics { contentDescription = shown.number.toList().joinToString(" ") },
    style = MaterialTheme.typography.headlineLarge.copy(
      color = LocalLook.current.text,
      lineHeight = 1.18.em,
      fontWeight = FontWeight.Light,
      fontFeatureSettings = "tnum",
      textAlign = TextAlign.Center,
    ),
    maxLines = 1,
    softWrap = false,
    autoSize = TextAutoSize.StepBased(minFontSize = 12.sp, maxFontSize = 66.sp, stepSize = 1.sp),
  )
  val says = underNumber(shown)
  // The new words fade in. They're in the same place, so a screen reader hears them as a change.
  val seen = remember { Animatable(1f) }
  var before by remember { mutableStateOf(says) }
  LaunchedEffect(says) {
    if (before == says) return@LaunchedEffect
    before = says
    seen.snapTo(0f)
    seen.animateTo(1f, Motion.fade)
  }
  Column(
    Modifier.graphicsLayer { alpha = seen.value }.semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite },
    horizontalAlignment = Alignment.CenterHorizontally,
  ) {
    Heading(stringResource(says.heading, readable(shown.name), number), Modifier.padding(top = 20.dp).widthIn(max = 290.dp))
    Detail(stringResource(says.detail), Modifier.padding(top = 6.dp))
  }
  Box(Modifier.heightIn(min = 44.dp), Alignment.Center) { if (!says.canSayYes) Waiting() }
  PillButton(
    stringResource(R.string.they_match),
    Modifier.fillMaxWidth(),
    icon = if (says.canSayYes) null else Icons.Check,
    isOn = says.canSayYes,
  ) { if (isInSight()) onAnswer(true) }
  val look = LocalLook.current
  PillButton(
    stringResource(R.string.no),
    Modifier.padding(top = 10.dp).fillMaxWidth(),
    look.circle,
    look.text,
  ) { onAnswer(false) }
}

/** Three dots that light up one after the other while someone else has to act. When nothing should move, they fade in and stay. */
@Composable
internal fun Waiting() {
  val ink = LocalLook.current.accent
  val seen = remember { Animatable(0f) }
  LaunchedEffect(Unit) { seen.animateTo(1f, Motion.fade) }
  val time = if (Motion.isStill) {
    null
  } else {
    rememberInfiniteTransition(label = "waiting").animateFloat(0f, 1f, infiniteRepeatable(tween(1200, easing = LinearEasing)), label = "time")
  }
  Canvas(Modifier.clearAndSetSemantics {}.size(40.dp, 8.dp)) {
    for (i in 0..2) {
      // Each is brightest a third of the way after the one before it.
      val away = time?.let { ((it.value - i / 3f + 1f) % 1f).let { along -> minOf(along, 1f - along) * 2f } } ?: 0f
      drawCircle(ink, 4.dp.toPx(), Offset(size.width / 2 + (i - 1) * 16.dp.toPx(), size.height / 2), (1f - .7f * away) * seen.value)
    }
  }
}

@Composable
fun ByItself(computer: Computer?, onAnswer: (Boolean) -> Unit, reach: Reach = Reach.Here) {
  // In Material the computer's name stands under its shape, and the question lies over that.
  if (isMaterial) MaterialConnected(computer, reach)
  ByItselfQuestion(computer, onAnswer)
}

@Composable
private fun ByItselfQuestion(computer: Computer?, onAnswer: (Boolean) -> Unit) = Question {
  Heading(stringResource(R.string.by_itself), Modifier.widthIn(max = 260.dp))
  Detail(
    stringResource(R.string.by_itself_detail, computer.inWords()),
    Modifier.padding(16.dp, 10.dp, 16.dp, 28.dp),
  )
  PillButton(stringResource(R.string.every_time_yes), Modifier.fillMaxWidth()) { onAnswer(true) }
  SoftButton(stringResource(R.string.only_open), Modifier.padding(top = 10.dp).fillMaxWidth()) { onAnswer(false) }
  Text(
    stringResource(R.string.change_later),
    Modifier.padding(top = 16.dp),
    color = LocalLook.current.quiet,
    style = MaterialTheme.typography.bodySmall,
    textAlign = TextAlign.Center,
  )
}

/**
 * Asked before a pairing link is used. Anyone can make such a link, so it shows where the link
 * points, as an address in numbers, and which computer it would replace. [paired] is that one's
 * name. The answer that changes nothing is the big one.
 */
@Composable
fun LinkQuestion(address: String, paired: String?, onAnswer: (Boolean) -> Unit) = SheetQuestion(
  stringResource(R.string.link_question),
  stringResource(if (paired == null) R.string.no_thanks else R.string.stay),
  stringResource(R.string.connect),
  onAnswer,
  changeColour = LocalLook.current.text,
) {
  val look = LocalLook.current
  // In Material it has a card's corners, and the soft button's own colour for what lies on it.
  val material = isMaterial
  val ink = if (material) MaterialTheme.colorScheme.onSecondaryContainer else look.text
  Row(
    Modifier.padding(top = 18.dp).fillMaxWidth().background(look.soft, RoundedCornerShape(if (material) 20.dp else 22.dp)).padding(16.dp, 12.dp),
    Arrangement.spacedBy(14.dp),
    Alignment.CenterVertically,
  ) {
    Icon(Drawings.Laptop, null, Modifier.size(32.dp), if (material) ink else look.accent)
    Column(Modifier.weight(1f)) {
      Text(address, color = ink, style = if (material) MaterialTheme.typography.titleMedium else MaterialTheme.typography.labelLarge)
      Text(stringResource(R.string.link_address), color = look.quiet, style = MaterialTheme.typography.bodySmall)
    }
  }
  if (paired != null) Detail(stringResource(R.string.link_replaces, paired), Modifier.padding(top = 16.dp))
  Detail(stringResource(R.string.link_warning), Modifier.padding(top = if (paired != null) 8.dp else 16.dp))
}

/** The engine couldn't load or start. Nothing works then, so this is all there is to see. */
@Composable
fun CannotStart(onAgain: () -> Unit) {
  val look = LocalLook.current
  if (isMaterial) return MaterialCannotStart(onAgain)
  Box(Modifier.fillMaxSize().background(look.back)) {
    Column(
      Modifier.fillMaxSize().verticalScroll(rememberScrollState()).statusBarsPadding().navigationBarsPadding().padding(start = 28.dp, end = 28.dp, top = 58.dp, bottom = 40.dp),
      Arrangement.Center,
      Alignment.CenterHorizontally,
    ) {
      Box(Modifier.size(96.dp).background(look.circle, CircleShape), Alignment.Center) {
        Icon(Drawings.Phone, null, Modifier.size(52.dp), look.accent)
      }
      Heading(stringResource(R.string.no_start), Modifier.padding(top = 24.dp))
      Detail(stringResource(R.string.no_start_detail), Modifier.padding(top = 8.dp))
      Detail(stringResource(R.string.received_stay), Modifier.padding(top = 8.dp, bottom = 28.dp))
      PillButton(stringResource(R.string.try_again), Modifier.widthIn(min = 200.dp), onClick = onAgain)
    }
    AppName(Modifier.align(Alignment.TopCenter).statusBarsPadding().padding(top = 12.dp))
  }
}
