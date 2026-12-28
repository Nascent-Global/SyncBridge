package com.nascent.syncbridge.first

import android.content.Context
import android.text.format.DateUtils
import android.view.accessibility.AccessibilityManager
import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedContentTransitionScope
import androidx.compose.animation.ContentTransform
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.hideFromAccessibility
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Start
import com.nascent.syncbridge.settings.Allowance
import com.nascent.syncbridge.settings.Need
import com.nascent.syncbridge.settings.Permissions
import com.nascent.syncbridge.settings.why
import com.nascent.syncbridge.shots.BeforePicker
import com.nascent.syncbridge.shots.Chosen
import com.nascent.syncbridge.shots.ShotsFolder
import com.nascent.syncbridge.ui.AppName
import com.nascent.syncbridge.ui.Cell
import com.nascent.syncbridge.ui.Form
import com.nascent.syncbridge.ui.Group
import com.nascent.syncbridge.ui.Heading
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.InPlainSight
import com.nascent.syncbridge.ui.MaterialIconButton
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.Shaped
import com.nascent.syncbridge.ui.SwitchLine
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.isTextLarge
import kotlinx.coroutines.delay

/** How long a tick is seen and felt before the app goes on by itself, in milliseconds. */
private const val SEEN_FOR = 600L

/** How long a step takes to follow a step, and the same when nothing should move. */
private const val STEP_TAKES = 250
private const val STEP_FADES = 150

/** The three kinds of screen the first start has. Between them it fades. Between two steps only the words move. */
private enum class Kind { Welcome, Steps, AllSet }

private val Place.kind
  get() = when (this) {
    Place.Welcome -> Kind.Welcome
    is Place.At -> Kind.Steps
    Place.AllSet -> Kind.AllSet
  }

/** Whether someone listens to a screen reader right now. Then nothing goes on by itself. */
private fun Context.listens() = getSystemService(AccessibilityManager::class.java)?.isTouchExplorationEnabled == true

/**
 * The first start: Welcome, the steps this phone has, and "All set". It's only drawn in Material.
 * Going back is one step back, with what was answered still as it was. On Welcome it leaves the app.
 */
@Composable
fun FirstStartPages(first: FirstStart, permissions: Permissions) {
  val folder = ShotsFolder.of(LocalContext.current)
  // Asked again whenever the app comes back to the front, because a folder can go at any time.
  val isInFront = LocalWindowInfo.current.isWindowFocused
  val chosen by produceState<Chosen?>(null, folder.tree, isInFront) { value = folder.state() }
  val hasFolder = chosen is Chosen.There || chosen == null && folder.tree != null
  // Until "Start" they follow what the phone allows. After it they're the ones that were there then.
  val steps = first.steps ?: stepsFor(permissions.phone, permissions.tried, hasFolder)
  var asksForFolder by remember { mutableStateOf(false) }
  BackHandler(first.place != Place.Welcome) { first.back() }
  Box(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.surface)) {
    AnimatedContent(first.place.kind, transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) }, label = "first") { kind ->
      when (kind) {
        Kind.Welcome -> Welcome(steps) { first.begin(steps) }
        Kind.Steps -> {
          // Kept, so that the step stays while it fades out.
          var step by remember { mutableStateOf((first.place as? Place.At)?.step) }
          (first.place as? Place.At)?.let { step = it.step }
          step?.let { now ->
            Steps(now, steps, first.wentBack, permissions, hasFolder, (chosen as? Chosen.There)?.name, onBack = { first.back() }, onNext = { first.next(Place.At(now)) }) { asksForFolder = true }
          }
        }
        Kind.AllSet -> AllSet(first.start, first::choose, permissions, onBack = { first.back() }, onFind = first::done)
      }
    }
    BeforePicker(asksForFolder) { asksForFolder = false }
  }
}

/** The computer, before its name is known. */
@Composable
private fun yourComputer() = stringResource(R.string.your_computer)

/**
 * One screen: what SyncBridge is, the network promise, and what comes next, by name. Nothing is
 * asked here. The numbers are the steps' numbers.
 */
@Composable
private fun Welcome(steps: List<Step>, onStart: () -> Unit) {
  val scheme = MaterialTheme.colorScheme
  Column(Modifier.fillMaxSize().statusBarsPadding().navigationBarsPadding()) {
    Box(Modifier.fillMaxWidth().height(48.dp), Alignment.Center) { AppName() }
    Column(Modifier.weight(1f).fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = 24.dp), horizontalAlignment = Alignment.CenterHorizontally) {
      Hero(Story.Welcome, Standing.Allowed, 148.dp)
      Text(stringResource(R.string.first_title), Modifier.semantics { heading() }, style = MaterialTheme.typography.titleLarge, textAlign = TextAlign.Center)
      Text(stringResource(R.string.first_promise), Modifier.padding(top = 6.dp), color = scheme.onSurfaceVariant, style = MaterialTheme.typography.bodyLarge, textAlign = TextAlign.Center)
      if (steps.isNotEmpty()) {
        Column(Modifier.padding(top = 20.dp).fillMaxWidth().background(scheme.surfaceContainer, RoundedCornerShape(20.dp)).padding(start = 20.dp, end = 20.dp, top = 14.dp, bottom = 10.dp)) {
          // Five on nearly every phone. One that has fewer is told how many.
          val plan = if (steps.size == Step.entries.size) stringResource(R.string.first_plan) else pluralStringResource(R.plurals.first_plan_fewer, steps.size, steps.size)
          Text(plan, Modifier.padding(bottom = 6.dp), color = scheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium)
          for ((i, step) in steps.withIndex()) {
            Row(Modifier.padding(vertical = 5.dp), Arrangement.spacedBy(12.dp)) {
              Text("${i + 1}", Modifier.widthIn(min = 14.dp), color = scheme.primary, style = MaterialTheme.typography.titleMedium.copy(fontFeatureSettings = "tnum"))
              Text(stringResource(step.heading), style = MaterialTheme.typography.bodyLarge)
            }
          }
        }
      }
    }
    Way(stringResource(R.string.first_start), isFilled = true, onClick = onStart)
  }
}

/**
 * A step: the way back and how far it is on top, the drawing of what the step is for, its heading,
 * its lines in one group, and the way on, which is always the lowest button. When a step follows
 * a step, the bar on top, the shape and the button stay, and the words move the way one reads.
 */
@Composable
private fun Steps(
  step: Step,
  steps: List<Step>,
  wentBack: Boolean,
  permissions: Permissions,
  hasFolder: Boolean,
  folderName: String?,
  onBack: () -> Unit,
  onNext: () -> Unit,
  onChooseFolder: () -> Unit,
) {
  val context = LocalContext.current
  val view = LocalView.current
  val here = lines(step, permissions.phone, permissions.tried, hasFolder)
  // No other app may draw over a button that allows something.
  InPlainSight()

  // Felt when one has just been allowed, not when it already was.
  val allowed = here.filter { it.how == How.Allowed }.map { it.ask }.toSet()
  var allowedBefore by remember(step) { mutableStateOf(allowed) }
  LaunchedEffect(allowed) {
    if ((allowed - allowedBefore).isNotEmpty()) Touch.PastThePoint.play(view)
    allowedBefore = allowed
  }

  // Once the step's last thing is allowed, the tick is seen and felt, and then the app goes on.
  // Someone who listens hears it instead, and finds "Next" under their finger.
  val head = remember { FocusRequester() }
  val onward = remember { FocusRequester() }
  val looked = remember(step) { arrayOfNulls<List<Stood>>(1) }
  LaunchedEffect(step, here) {
    val before = looked[0]
    looked[0] = here
    val listens = context.listens()
    if (before == null) {
      // The focus lands on the heading when a step opens, so that what it's for is heard first.
      if (listens) runCatching { head.requestFocus() }
    } else if (goesOnByItself(before, here, listens)) {
      delay(SEEN_FOR)
      onNext()
    } else if (listens && !isDone(before) && isDone(here)) {
      runCatching { onward.requestFocus() }
    }
  }

  val (at, of) = progress(step, steps)
  val way = if (LocalLayoutDirection.current == LayoutDirection.Rtl) -1 else 1
  val far = with(LocalDensity.current) { 24.dp.roundToPx() } * way * (if (wentBack) -1 else 1)
  Column(Modifier.fillMaxSize().statusBarsPadding().navigationBarsPadding()) {
    StepsBar(at, of, onBack)
    Column(Modifier.weight(1f).fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = 16.dp), horizontalAlignment = Alignment.CenterHorizontally) {
      Hero(step.story, standing(here), drawingSize(here.size, isTextLarge(1.6f)).dp)
      AnimatedContent(
        step,
        transitionSpec = { following(far) },
        label = "step",
      ) { shown ->
        // While it moves out, it's still the step it was.
        val its = if (shown == step) here else lines(shown, permissions.phone, permissions.tried, hasFolder)
        val first = filled(its)
        Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) {
          // Only someone who listens needs the heading to take the focus.
          val takesFocus = shown == step && remember(shown) { context.listens() }
          Heading(stringResource(shown.heading), Modifier.padding(horizontal = 8.dp).then(if (takesFocus) Modifier.focusRequester(head).focusable() else Modifier))
          Group(Modifier.padding(top = 16.dp, bottom = 8.dp)) {
            for (line in its) {
              StepLine(line, isFilled = line.ask == first, permissions, folderName) {
                if (line.ask == Ask.Folder) onChooseFolder() else line.ask.need?.let(permissions::allow)
              }
            }
          }
        }
      }
    }
    Way(stringResource(wayOn(here).words), isFilled = filled(here) == null, Modifier.focusRequester(onward), onClick = onNext)
  }
}

/** How a step follows a step: 24 dp the way one reads, while it fades. When nothing should move, it only fades. */
private fun AnimatedContentTransitionScope<Step>.following(far: Int): ContentTransform =
  if (Motion.isStill) {
    fadeIn(tween(STEP_FADES)) togetherWith fadeOut(tween(STEP_FADES))
  } else {
    (slideInHorizontally(tween(STEP_TAKES)) { far } + fadeIn(tween(STEP_TAKES))) togetherWith
      (slideOutHorizontally(tween(STEP_TAKES)) { -far } + fadeOut(tween(STEP_TAKES))) using SizeTransform(clip = false)
  }

/**
 * On top of every step: the way back, how far it is as a line that fills, and the same in words.
 * A screen reader hears the two as one thing, "Step 2 of 5", and never as a percentage.
 */
@Composable
private fun StepsBar(at: Int, of: Int, onBack: () -> Unit) {
  val scheme = MaterialTheme.colorScheme
  val spoken = stringResource(R.string.step_count_spoken, at, of)
  Row(Modifier.fillMaxWidth().heightIn(min = 56.dp).padding(start = 4.dp, end = 20.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
    MaterialIconButton(Icons.Back, stringResource(R.string.back), ink = scheme.onSurface, onClick = onBack)
    Row(Modifier.weight(1f).clearAndSetSemantics { contentDescription = spoken }, Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
      Filling(at.toFloat() / of.coerceAtLeast(1), Modifier.weight(1f))
      Text(stringResource(R.string.step_count, at, of), color = scheme.onSurfaceVariant, style = MaterialTheme.typography.labelLarge.copy(fontFeatureSettings = "tnum"))
    }
  }
}

/** Material's line that fills when the length is known: what's done, a gap, what's left, and a dot where it ends. */
@Composable
private fun Filling(share: Float, modifier: Modifier) {
  val scheme = MaterialTheme.colorScheme
  val shown by animateFloatAsState(share.coerceIn(0f, 1f), if (Motion.isStill) snap() else tween(STEP_TAKES), label = "far")
  val isRightToLeft = LocalLayoutDirection.current == LayoutDirection.Rtl
  Canvas(modifier.height(4.dp)) {
    val round = CornerRadius(size.height / 2)
    val done = size.width * shown
    val gap = 4.dp.toPx()
    // From the side where reading starts.
    fun bar(from: Float, to: Float) = if (isRightToLeft) Offset(size.width - to, 0f) else Offset(from, 0f)
    if (done > 0f) drawRoundRect(scheme.primary, bar(0f, done), Size(done, size.height), round)
    val rest = size.width - done - gap
    if (rest > 0f) {
      drawRoundRect(scheme.secondaryContainer, bar(done + gap, size.width), Size(rest, size.height), round)
      drawCircle(scheme.primary, size.height / 2, Offset(if (isRightToLeft) size.height / 2 else size.width - size.height / 2, size.height / 2))
    }
  }
}

/**
 * The drawing of what a step is for, in a shape that says how the step stands: six scallops on
 * grey while something is open, nine in the computer's colour once all is allowed, a grey square
 * when nothing is. The shape stays where it is from step to step and turns into the next one's.
 * A screen reader hears nothing of it: it repeats the heading.
 */
@Composable
private fun Hero(story: Story, standing: Standing, size: Dp) {
  val scheme = MaterialTheme.colorScheme
  val (form, ground) = when (standing) {
    Standing.Open -> Form.Cookie6 to scheme.surfaceContainer
    Standing.Allowed -> Form.Cookie9 to scheme.primaryContainer
    Standing.No -> Form.Square to scheme.surfaceContainerHighest
  }
  val across by animateDpAsState(size, if (Motion.isStill) snap() else tween(STEP_TAKES), label = "size")
  Box(Modifier.fillMaxWidth().padding(top = 4.dp, bottom = 12.dp).clearAndSetSemantics { hideFromAccessibility() }, Alignment.Center) {
    Shaped(form, ground, Modifier.size(across)) {
      AnimatedContent(story, transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) }, label = "drawing") { shown ->
        // A step that's done when it opens has nothing left to tell: its last picture is there.
        val plays = remember { standing != Standing.Allowed || shown == Story.Welcome }
        StoryDrawing(shown, isGrey = standing == Standing.No && shown == story, plays, drawingScale(shown, across.value))
      }
    }
  }
}

/**
 * One thing to allow: the Permissions page's line. Its name, one sentence of why, what's off
 * after a no, how it stands as an icon and a word, and one button. Once it's allowed it folds to
 * its name and its tick. A screen reader hears the words as one thing, and the button with the
 * line's name, because several lines have the same word on theirs.
 */
@Composable
private fun StepLine(line: Stood, isFilled: Boolean, permissions: Permissions, folderName: String?, onAct: () -> Unit) {
  val scheme = MaterialTheme.colorScheme
  val context = LocalContext.current
  val need = line.ask.need
  val name = stringResource(need?.title ?: R.string.shots_folder)
  val stands = when {
    line.ask == Ask.Folder -> if (line.how == How.Allowed) folderName?.let { stringResource(R.string.shots_chosen, it) }.orEmpty() else stringResource(R.string.shots_none)
    line.how == How.Allowed -> stringResource(R.string.allowed)
    // What can't be checked never says "Allowed", and before a visit it says nothing.
    line.how == How.Opened -> stringResource(R.string.perm_opened, DateUtils.formatDateTime(context, line.openedAt ?: 0, DateUtils.FORMAT_SHOW_DATE))
    line.ask == Ask.Autostart -> ""
    else -> stringResource(R.string.not_allowed_yet)
  }
  Cell {
    AnimatedContent(
      line.how == How.Allowed,
      transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) using SizeTransform(clip = false) { _, _ -> Motion.grow } },
      label = "line",
    ) { isFolded ->
      if (isFolded) {
        Row(
          Modifier.fillMaxWidth().heightIn(min = 40.dp).semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite },
          Arrangement.spacedBy(12.dp),
          Alignment.CenterVertically,
        ) {
          Text(name, Modifier.weight(1f), style = MaterialTheme.typography.titleMedium)
          Stands(stands, hasTick = true)
        }
      } else {
        Column(Modifier.fillMaxWidth()) {
          val why = if (need == null) stringResource(R.string.shots_why) else permissions.why(need, yourComputer())
          // What's off, once someone has said no. And for the local network, where Android keeps it.
          val without = line.ask.without?.takeIf { line.how == How.No || line.how == How.Never }?.let { stringResource(it) }
          val where = if (line.ask == Ask.Network && line.how == How.Never) stringResource(R.string.perm_network_where) else null
          // One stop for a screen reader: the name, the sentences and how it stands.
          val spoken = listOfNotNull(name, why, without, where, stands.takeIf { it.isNotEmpty() }).joinToString("\n")
          Column(Modifier.fillMaxWidth().clearAndSetSemantics { contentDescription = spoken }) {
            Text(name, style = MaterialTheme.typography.titleMedium)
            Text(why, Modifier.padding(top = 2.dp), color = scheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium)
            if (without != null) Text(without, Modifier.padding(top = 6.dp), style = MaterialTheme.typography.bodyMedium)
            if (where != null) Text(where, Modifier.padding(top = 6.dp), color = scheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium)
          }
          FlowRow(Modifier.padding(top = 10.dp).fillMaxWidth().heightIn(min = 24.dp), Arrangement.SpaceBetween, Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
            Stands(stands, hasTick = false, Modifier.padding(end = 12.dp).clearAndSetSemantics { hideFromAccessibility() })
            if (line.button != null) {
              val words = stringResource(line.button)
              val label = stringResource(R.string.perm_label, words, name)
              Soft(words, isFilled, Modifier.semantics { contentDescription = label }, onAct)
            }
          }
        }
      }
    }
  }
}

/** How a line stands: a tick when it's allowed, and a word. Never colour alone. */
@Composable
private fun Stands(words: String, hasTick: Boolean, modifier: Modifier = Modifier) {
  Row(modifier, Arrangement.spacedBy(6.dp), Alignment.CenterVertically) {
    if (hasTick) Icon(Icons.Check, null, Modifier.size(20.dp), MaterialTheme.colorScheme.primary)
    if (words.isNotEmpty()) Text(words, style = MaterialTheme.typography.labelLarge)
  }
}

/** A line's button: filled when it's the next thing nobody has answered, quiet otherwise. It changes between the two without a jump. */
@Composable
private fun Soft(words: String, isFilled: Boolean, modifier: Modifier = Modifier, onClick: () -> Unit) {
  val scheme = MaterialTheme.colorScheme
  val ground by animateColorAsState(if (isFilled) scheme.primary else scheme.secondaryContainer, Motion.tint, label = "ground")
  val ink by animateColorAsState(if (isFilled) scheme.onPrimary else scheme.onSecondaryContainer, Motion.tint, label = "ink")
  PillButton(words, modifier, ground, ink, height = 48.dp, side = 20.dp, onClick = onClick)
}

/** The way on: always the lowest button, full width, where the thumb is. Filled when nothing else on the screen is. */
@Composable
private fun Way(words: String, isFilled: Boolean, modifier: Modifier = Modifier, onClick: () -> Unit) {
  val scheme = MaterialTheme.colorScheme
  val ground by animateColorAsState(if (isFilled) scheme.primary else scheme.secondaryContainer, Motion.tint, label = "ground")
  val ink by animateColorAsState(if (isFilled) scheme.onPrimary else scheme.onSecondaryContainer, Motion.tint, label = "ink")
  PillButton(words, Modifier.padding(start = 24.dp, end = 24.dp, top = 8.dp, bottom = 24.dp).fillMaxWidth().then(modifier), ground, ink, onClick = onClick)
}

/**
 * Everything that's on from the start, each with its switch, in one container, before any computer
 * is connected. A switch works at once. What's chosen here is what the first computer starts with:
 * nothing is on while there's no computer. What the phone doesn't allow yet for something that's
 * on is said under its switch, with the button that asks.
 */
@Composable
private fun AllSet(start: Start, onChoose: (Start) -> Unit, permissions: Permissions, onBack: () -> Unit, onFind: () -> Unit) {
  val scheme = MaterialTheme.colorScheme
  val computer = yourComputer()
  InPlainSight()
  // What keeps the connection while the app is closed, and isn't allowed. What can't be checked isn't one of them.
  val closed = permissions.lines.firstOrNull { it.need in setOf(Need.Background, Need.Notices, Need.Battery) && it.answer == Allowance.NotYet }?.need.takeIf { start.byItself }
  val alerts = Need.ReadAlerts.takeIf { start.showsAlerts && permissions.lines.any { it.need == Need.ReadAlerts && it.answer == Allowance.NotYet } }
  Column(Modifier.fillMaxSize().statusBarsPadding().navigationBarsPadding()) {
    Row(Modifier.fillMaxWidth().heightIn(min = 56.dp).padding(start = 4.dp), verticalAlignment = Alignment.CenterVertically) {
      MaterialIconButton(Icons.Back, stringResource(R.string.back), ink = scheme.onSurface, onClick = onBack)
    }
    Column(Modifier.weight(1f).fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = 16.dp)) {
      Text(stringResource(R.string.all_set), Modifier.padding(horizontal = 8.dp).semantics { heading() }, style = MaterialTheme.typography.headlineLarge)
      Text(stringResource(R.string.all_set_detail), Modifier.padding(start = 8.dp, end = 8.dp, top = 4.dp, bottom = 16.dp), color = scheme.onSurfaceVariant, style = MaterialTheme.typography.bodyLarge)
      Group(Modifier.padding(bottom = 8.dp)) {
        SwitchLine(stringResource(R.string.setting_by_itself), stringResource(R.string.perm_by_itself_why), start.byItself) { onChoose(start.copy(byItself = it)) }
        if (closed != null) {
          // Notifications are said as Home's card says them. The rest is about being stopped.
          val words = if (closed == Need.Notices) stringResource(R.string.missing_notices, computer) else stringResource(R.string.all_set_may_stop)
          Needs(words) { permissions.allow(closed) }
        }
        SwitchLine(stringResource(R.string.setting_take), stringResource(R.string.setting_take_detail, computer), start.takesWithoutAsking) { onChoose(start.copy(takesWithoutAsking = it)) }
        SwitchLine(stringResource(R.string.clip_sync), stringResource(R.string.clip_empty), start.syncsClipboard) { onChoose(start.copy(syncsClipboard = it)) }
        SwitchLine(stringResource(R.string.alerts_show, computer), stringResource(R.string.alerts_locked), start.showsAlerts) { onChoose(start.copy(showsAlerts = it)) }
        if (alerts != null) Needs(stringResource(R.string.alerts_not_allowed)) { permissions.allow(alerts) }
        SwitchLine(
          stringResource(R.string.setting_ring, computer),
          if (start.mayRing) stringResource(R.string.setting_ring_on) else stringResource(R.string.setting_ring_off, computer),
          start.mayRing,
        ) { onChoose(start.copy(mayRing = it)) }
      }
    }
    Column(Modifier.fillMaxWidth().padding(start = 24.dp, end = 24.dp, top = 8.dp, bottom = 24.dp), horizontalAlignment = Alignment.CenterHorizontally) {
      val foot = if (closed != null || alerts != null) R.string.all_set_missing else R.string.all_set_change
      Text(stringResource(foot), Modifier.padding(bottom = 10.dp), color = scheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium, textAlign = TextAlign.Center)
      PillButton(stringResource(R.string.find_my_computer), Modifier.fillMaxWidth(), onClick = onFind)
    }
  }
}

/** Under a switch: what the phone doesn't allow yet for it, and the button that asks. */
@Composable
private fun Needs(words: String, onAllow: () -> Unit) {
  Cell {
    FlowRow(Modifier.fillMaxWidth(), Arrangement.spacedBy(12.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
      Text(words, Modifier.weight(1f).widthIn(min = 150.dp), style = MaterialTheme.typography.bodyMedium)
      val label = stringResource(R.string.perm_label, stringResource(R.string.allow), words)
      Soft(stringResource(R.string.allow), isFilled = false, Modifier.semantics { contentDescription = label }, onAllow)
    }
  }
}
