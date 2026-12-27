package com.nascent.syncbridge.files

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.AnimationVector1D
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.input.pointer.util.addPointerInputChange
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Direction
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.link.Status
import com.nascent.syncbridge.link.Transfer
import com.nascent.syncbridge.ui.AwayNote
import com.nascent.syncbridge.ui.ComputerChip
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.Hairline
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Label
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.RoundButton
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.isMaterial
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/**
 * One screen, with no halves and no labels. On top the slot, where files from the computer come
 * out like paper from a printer. Below it everything that moved, newest first. At the bottom three
 * papers tucked behind "Send files": flick one up, or tap the button. They lie over the list, which
 * runs on under them and has room at its end, so its last row comes fully clear. While the computer
 * is away the papers make way for a card that says so.
 */
@Composable
fun FilesList(
  bridge: Bridge,
  reach: Reach,
  /** Leads to "Take files without asking". */
  onTaking: () -> Unit,
  /** Leads to what a file's question needs to open by itself. */
  onAskOver: () -> Unit,
  onSettings: () -> Unit,
) {
  val context = LocalContext.current
  val isAway = reach == Reach.Away
  val nudge = remember { Nudge(context) }
  val pick = filePicker {
    nudge.sent()
    bridge.send(it, isPicked = true)
  }
  // What the computer is sending right now, or asking to send. Those are in bubbles under the
  // slot until they're here. Then they join the list like everything else.
  val arriving = bridge.transfers.filter {
    it.direction == Direction.ToPhone && (it.status == Status.Offered || it.status == Status.Waiting || it.status is Status.Moving)
  }
  val files = bridge.transfers - arriving.toSet()

  // A row that's there when the screen opens is simply there. Later ones join.
  var isOpen by remember { mutableStateOf(false) }
  val known = remember { mutableSetOf<Long>() }
  LaunchedEffect(Unit) { isOpen = true }

  // Until someone has sent a file from here, the front paper lifts once by itself, and the first
  // time a paper peeks out of the slot after it. It shows both ways without a word.
  val lift = remember { Animatable(0f) }
  var isPeeking by remember { mutableStateOf(false) }
  var hasNudged by remember { mutableStateOf(false) }
  val density = LocalDensity.current
  val mayNudge = !isAway && arriving.isEmpty()
  LaunchedEffect(mayNudge) {
    if (!mayNudge || hasNudged || !nudge.isDue || Motion.isStill) return@LaunchedEffect
    delay(BEFORE_NUDGE)
    hasNudged = true
    val isFirst = nudge.isFirst
    nudge.shown()
    lift.animateTo(0f, Motion.pop, with(density) { NUDGE.toPx() })
    if (isFirst) {
      isPeeking = true
      delay(PEEK)
      isPeeking = false
    }
  }

  // One line under a file that moved, once ever each. It stays until Files is left or the file is
  // gone from the list, and only then the next one can come.
  val hints = remember { Hints(context) }
  var hint by remember { mutableStateOf<HintAt?>(null) }
  LaunchedEffect(files.filter { it.status == Status.Finished }.map { it.id }) {
    if (files.none { it.id == hint?.file }) hint = null
    if (hint == null) hint = hints.next(files, bridge.takesWithoutAsking)
  }

  val slot = stringResource(R.string.files_slot, bridge.computer?.name.orEmpty())
  val material = isMaterial
  var bottom by remember { mutableStateOf(PAPERS) }
  Column(Modifier.fillMaxSize()) {
    ComputerChip(bridge, reach, onSettings)
    // How much of the file that's coming is here, for the paper in Material's slot.
    val come = arriving.firstOrNull()?.let { first -> (first.status as? Status.Moving)?.takeIf { first.size > 0 }?.let { it.bytes / first.size.toFloat() } } ?: 0f
    Slot(
      arriving.isNotEmpty() || isPeeking,
      Modifier.align(Alignment.CenterHorizontally).padding(top = 6.dp).semantics { contentDescription = slot },
      come,
    )
    Box(Modifier.weight(1f).fillMaxWidth()) {
      // Under the papers the list goes on. The card that takes their place is a thing of its own.
      val (below, atEnd) = if (isAway) bottom to 0.dp else 0.dp to bottom
      if (arriving.isEmpty() && files.isEmpty()) {
        val nothing = stringResource(R.string.files_none)
        Box(Modifier.fillMaxSize().padding(bottom = bottom), Alignment.Center) {
          // In Material, an empty shelf. No sentence goes with either drawing.
          if (material) Shelf(Modifier.semantics { contentDescription = nothing }) else NothingYet(Modifier.semantics { contentDescription = nothing })
        }
      } else {
        // Material's rows and bubbles bring their own room at the sides.
        Column(Modifier.fillMaxSize().padding(bottom = below).verticalScroll(rememberScrollState()).padding(horizontal = if (material) 8.dp else 24.dp).padding(bottom = atEnd)) {
          for ((i, file) in arriving.withIndex()) key(file.id) { Bubble(file, bridge, hasTail = i == 0) }
          for (file in files) key(file.id) { Joining(isNew = { known.add(file.time) && isOpen }) {
            File(file, bridge, hint?.hint.takeIf { file.id == hint?.file }) { if (it == Hint.Take) onTaking() else onAskOver() }
          } }
        }
      }
      AnimatedContent(
        isAway,
        Modifier.align(Alignment.BottomCenter).onSizeChanged { bottom = with(density) { it.height.toDp() } },
        transitionSpec = {
          (fadeIn(Motion.fade) + Motion.rise) togetherWith (fadeOut(Motion.fade) + Motion.sink) using SizeTransform(clip = false) { _, _ -> Motion.grow }
        },
        contentAlignment = Alignment.BottomCenter,
        label = "sending",
      ) { off ->
        val side = if (material) 16.dp else 24.dp
        if (off) AwayNote(bridge, Modifier.padding(start = side, end = side, top = 10.dp, bottom = if (material) 16.dp else 14.dp)) else Papers(lift, pick)
      }
    }
  }
}

/** The room that the papers and the button take, with text of the usual size. */
private val PAPERS = 152.dp

/** How long Files is open before the paper lifts by itself. */
private const val BEFORE_NUDGE = 400L

/** How fast it starts. With the spring it comes back on, that takes it 24 dp up. */
private val NUDGE = 526.dp

/** How long the paper in the slot stays out. */
private const val PEEK = 300L

/** A row that comes while the screen is open slides in a little and fades. It gets a new number once it's on its way, and is the same row then. */
@Composable
private fun Joining(isNew: () -> Boolean, content: @Composable () -> Unit) {
  val share = remember { Animatable(if (isNew()) 0f else 1f) }
  LaunchedEffect(Unit) { share.animateTo(1f, Motion.join) }
  Column(
    Modifier.graphicsLayer {
      alpha = share.value
      translationY = Motion.aside(-12.dp.toPx() * (1 - share.value))
    },
  ) { content() }
}

/**
 * Where files from the computer come out. The paper is only just visible while nothing happens,
 * and comes a little further out while the computer is saying something.
 */
@Composable
private fun Slot(isBusy: Boolean, modifier: Modifier = Modifier, come: Float = 0f) {
  val look = LocalLook.current
  if (isMaterial) return MaterialSlot(isBusy, come, modifier)
  val out by animateFloatAsState(if (isBusy) 1f else 0f, Motion.pop, label = "paper")
  Box(modifier.size(132.dp, 44.dp), Alignment.TopCenter) {
    Box(
      Modifier
        .padding(top = 6.dp)
        .size(96.dp, 20.dp + 10.dp * out)
        .clip(RoundedCornerShape(bottomStart = 16.dp, bottomEnd = 16.dp))
        .background(look.slotPaper)
        .border(1.5.dp, look.accent.copy(alpha = .45f), RoundedCornerShape(bottomStart = 16.dp, bottomEnd = 16.dp)),
    )
    Box(Modifier.size(132.dp, 12.dp).background(look.body, CircleShape), Alignment.CenterEnd) {
      Box(Modifier.padding(end = 5.dp).size(6.dp).background(look.slotLight, CircleShape))
    }
  }
}

/**
 * Something the computer is saying: "take this?", and then how far it is. A rounded rectangle
 * with a small tail that points up at the slot, in the darker shade that belongs to the computer.
 * The name has the whole width, because it's what the answer depends on.
 */
@Composable
private fun Bubble(file: Transfer, bridge: Bridge, hasTail: Boolean) {
  val look = LocalLook.current
  if (isMaterial) return MaterialBubble(file, bridge, hasTail)
  val shade = look.fromComputer
  val status = file.status
  val isOffered = status == Status.Offered
  // It grows out of the slot.
  val size = remember { Animatable(if (Motion.isStill) 1f else .9f) }
  val seen = remember { Animatable(0f) }
  LaunchedEffect(Unit) { launch { size.animateTo(1f, Motion.bubble) } }
  LaunchedEffect(Unit) { seen.animateTo(1f, Motion.fade) }
  Box(
    Modifier
      .fillMaxWidth()
      .graphicsLayer {
        transformOrigin = TransformOrigin(.5f, 0f)
        scaleX = size.value
        scaleY = size.value
        alpha = seen.value
      }
      .padding(top = 6.dp, bottom = 10.dp),
    Alignment.TopCenter,
  ) {
    if (hasTail) {
      Box(Modifier.offset(y = (-7).dp).size(18.dp).graphicsLayer { rotationZ = 45f }.background(shade, RoundedCornerShape(4.dp)))
    }
    Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(24.dp)).background(shade).padding(start = 16.dp, end = 14.dp, top = 14.dp, bottom = 14.dp)) {
      Row(Modifier.heightIn(min = 48.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        Icon(drawingFor(file), null, Modifier.size(34.dp), look.accent)
        Column(Modifier.weight(1f)) {
          Text(
            readable(file.name),
            maxLines = 3,
            overflow = TextOverflow.Ellipsis,
            fontWeight = FontWeight.Medium,
            style = MaterialTheme.typography.bodyLarge,
          )
          Text(
            when (status) {
              is Status.Moving -> progress(status.bytes, file.size)
              // Only how much it is. The bubble already says who it's from.
              Status.Offered -> file.files?.let { pluralStringResource(R.plurals.files_size, it, it, short(file.size)) } ?: short(file.size)
              else -> stringResource(R.string.file_next)
            },
            color = look.quiet,
            style = MaterialTheme.typography.bodySmall,
          )
        }
        if (!isOffered) {
          RoundButton(Icons.Close, stringResource(R.string.file_stop, file.name), 48.dp, Color.Transparent, look.text) { bridge.cancel(file.id) }
        }
      }
      if (isOffered) {
        OfferAnswers(file.id, look.front, 48.dp, Modifier.padding(top = 12.dp)) { bridge.answerOffer(file.id, it) }
      } else {
        HowFar(file, look.front, Modifier.padding(top = 8.dp, bottom = 4.dp))
      }
    }
  }
}

/** A thin bar for how much of a file has moved. */
@Composable
private fun HowFar(file: Transfer, back: Color, modifier: Modifier) {
  val status = file.status
  val done by animateFloatAsState(
    if (status is Status.Moving && file.size > 0) status.bytes / file.size.toFloat() else 0f,
    Motion.fade,
    label = "done",
  )
  Box(modifier.fillMaxWidth().height(3.dp).background(back, CircleShape)) {
    Box(Modifier.fillMaxWidth(done.coerceIn(0f, 1f)).height(3.dp).background(LocalLook.current.accent, CircleShape))
  }
}

/** How far a paper has to be flicked up before it counts, and how far it goes with the thumb at most. */
internal val FAR_ENOUGH = 56.dp
internal val FARTHEST = 90.dp

/** How much further it flies, once it's let go. */
internal val AWAY = 200.dp

/**
 * Three papers close together, tucked behind the send button. Flicking them up sends, and so does
 * the button. They're whole papers and nothing clips them: they rise over the list, and the only
 * place one disappears is behind the button. [lift] is how far up the front one is.
 */
@Composable
private fun Papers(lift: Animatable<Float, AnimationVector1D>, onSend: () -> Unit) {
  val look = LocalLook.current
  if (isMaterial) return MaterialPapers(lift, onSend)
  val view = LocalView.current
  val scope = rememberCoroutineScope()
  val seen = remember { Animatable(1f) }
  val (enough, farthest, away) = with(LocalDensity.current) { Triple(FAR_ENOUGH.toPx(), FARTHEST.toPx(), AWAY.toPx()) }
  // Past the point it leaves upwards as fast as it was flicked. Sooner, it springs back.
  val letGo = { speed: Float ->
    if (lift.value > enough) {
      onSend()
      scope.launch { seen.animateTo(0f, Motion.light) }
      scope.launch {
        lift.animateTo(lift.value + Motion.aside(away), Motion.leave, speed.coerceAtLeast(0f))
        lift.animateTo(0f, Motion.pop)
        seen.animateTo(1f, Motion.fade)
      }
    } else {
      scope.launch { lift.animateTo(0f, Motion.pop) }
    }
  }
  Box(Modifier.fillMaxWidth().heightIn(min = PAPERS), Alignment.TopCenter) {
    Box(
      Modifier
        .size(220.dp, 104.dp)
        .pointerInput(Unit) {
          val speed = VelocityTracker()
          detectVerticalDragGestures(
            onDragStart = { speed.resetTracking() },
            onDragEnd = { letGo(-speed.calculateVelocity().y) },
            onDragCancel = { scope.launch { lift.animateTo(0f, Motion.pop) } },
          ) { change, dragged ->
            speed.addPointerInputChange(change)
            val to = (lift.value - dragged).coerceIn(0f, farthest)
            if (lift.value <= enough && to > enough) Touch.PastThePoint.play(view)
            scope.launch(start = CoroutineStart.UNDISPATCHED) { lift.snapTo(to) }
          }
        },
      Alignment.BottomCenter,
    ) {
      for ((x, turn, drawing) in listOf(Triple(-38, -13f, Drawings.Text), Triple(38, 13f, Drawings.Image))) {
        Paper(
          drawing,
          Modifier.offset(x.dp, 6.dp).graphicsLayer {
            rotationZ = turn
            translationY = -lift.value.coerceAtMost(farthest) * .55f
          }.size(60.dp, 74.dp),
          look.paper.copy(alpha = .75f),
          look.accent,
        )
      }
      Paper(
        Drawings.Film,
        Modifier.graphicsLayer {
          translationY = -lift.value
          alpha = seen.value
        }.size(68.dp, 84.dp),
        look.paper,
        look.accent,
      )
    }
    // Its middle is where the papers end, whatever size its words have.
    Box(Modifier.padding(top = 56.dp, bottom = 0.dp).heightIn(min = 96.dp), Alignment.Center) {
      PillButton(stringResource(R.string.send_files), side = 26.dp, icon = Icons.Send, onClick = onSend)
    }
  }
}

/**
 * One file or folder in the list: which way it went, how far it is, and what can be done about it.
 * One that came from the computer opens with a tap, unless it would install something.
 */
@Composable
private fun File(file: Transfer, bridge: Bridge, hint: Hint?, onHint: (Hint) -> Unit) {
  val look = LocalLook.current
  val context = LocalContext.current
  val scope = rememberCoroutineScope()
  val status = file.status
  val isUp = file.direction == Direction.ToComputer
  val isBad = status is Status.Stopped
  // Why it didn't open, after a tap. Some reasons mean that another tap can't help either.
  var trouble by remember(file.id) { mutableStateOf<Int?>(null) }
  var isOpening by remember { mutableStateOf(false) }
  val canOpen = !isUp && status == Status.Finished && (file.files != null || file.saved != null && !installs(file.name)) &&
    (trouble == null || trouble == R.string.open_nothing)
  val touch = if (!canOpen) Modifier else Modifier.clickable(onClickLabel = stringResource(R.string.open), role = Role.Button) {
    if (isOpening) return@clickable
    isOpening = true
    scope.launch {
      trouble = open(context, file)
      isOpening = false
    }
  }
  if (isMaterial) {
    MaterialFile(file, bridge, isUp, trouble, canOpen, touch)
    AnimatedVisibility(hint != null, enter = expandVertically(Motion.grow) + fadeIn(Motion.fade), exit = shrinkVertically(Motion.grow) + fadeOut(Motion.fade)) {
      var last by remember { mutableStateOf(hint) }
      if (hint != null) last = hint
      last?.let { Said(it, bridge.computer?.name.orEmpty()) { onHint(it) } }
    }
    return
  }
  Row(Modifier.fillMaxWidth().then(touch).heightIn(min = 72.dp).padding(vertical = 8.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
    Icon(drawingFor(file), null, Modifier.size(32.dp), look.accent)
    Column(Modifier.weight(1f)) {
      Text(readable(file.name), maxLines = 1, overflow = TextOverflow.MiddleEllipsis, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
      val ink = if (isBad || trouble != null) look.danger else look.quiet
      Row(horizontalArrangement = Arrangement.spacedBy(5.dp)) {
        Icon(if (isUp) Icons.Up else Icons.Down, null, Modifier.padding(top = 2.5.dp).size(13.dp), ink)
        Text(
          trouble?.let { stringResource(it) } ?: when (status) {
            is Status.Moving -> progress(status.bytes, file.size)
            is Status.Stopped -> status.reason
            Status.Finished -> stringResource(if (isUp) R.string.file_sent else R.string.file_saved)
            Status.Waiting, Status.Offered -> stringResource(R.string.file_next)
          },
          // What came of the tap is said aloud too.
          if (trouble == null) Modifier else Modifier.semantics { liveRegion = LiveRegionMode.Polite },
          color = ink,
          style = MaterialTheme.typography.bodySmall,
        )
      }
      if (status is Status.Moving) HowFar(file, look.soft, Modifier.padding(top = 6.dp))
    }
    when {
      canOpen -> Text(
        stringResource(R.string.open),
        Modifier.padding(horizontal = 2.dp),
        color = look.accent,
        fontWeight = FontWeight.Medium,
        style = MaterialTheme.typography.bodyLarge,
      )
      // It's gone, or can't be opened from here. The line under the name says so.
      trouble != null -> Unit
      status == Status.Finished -> Icon(Icons.Check, null, Modifier.padding(end = 14.dp).size(20.dp), look.accent)
      isBad && isUp && bridge.reach == Reach.Here ->
        RoundButton(Icons.Retry, stringResource(R.string.try_again), 48.dp, Color.Transparent, look.text) { bridge.resend(file.id) }
      else -> {
        val label = stringResource(if (isBad) R.string.file_forget else R.string.file_stop, file.name)
        RoundButton(Icons.Close, label, 48.dp, Color.Transparent, look.text) { bridge.cancel(file.id) }
      }
    }
  }
  // It makes room for itself while it fades in. When nothing should move, it only fades.
  AnimatedVisibility(hint != null, enter = expandVertically(Motion.grow) + fadeIn(Motion.fade), exit = shrinkVertically(Motion.grow) + fadeOut(Motion.fade)) {
    var last by remember { mutableStateOf(hint) }
    if (hint != null) last = hint
    last?.let { Said(it, bridge.computer?.name.orEmpty()) { onHint(it) } }
  }
  Hairline()
}

/** A hint, under the words of its file. One that leads somewhere is violet and has a caret, and the one that only tells is plain words. */
@Composable
private fun Said(hint: Hint, name: String, onClick: () -> Unit) {
  val look = LocalLook.current
  // Under the words of its file, which start further in in Material.
  val start = if (isMaterial) 76.dp else 46.dp
  if (hint == Hint.Share) {
    Label(stringResource(R.string.hint_share), Modifier.padding(start = start, top = 8.dp, bottom = 12.dp))
    return
  }
  Row(
    Modifier.fillMaxWidth().clickable(role = Role.Button, onClick = onClick).heightIn(min = 48.dp).padding(start = start, top = 8.dp, bottom = 12.dp),
    Arrangement.spacedBy(4.dp),
    Alignment.CenterVertically,
  ) {
    Text(
      if (hint == Hint.Take) stringResource(R.string.hint_take, name) else stringResource(R.string.hint_over),
      Modifier.weight(1f, fill = false),
      color = look.accent,
      fontWeight = FontWeight.Medium,
      style = MaterialTheme.typography.bodySmall,
    )
    Icon(Icons.Caret, null, Modifier.size(16.dp), look.accent)
  }
}
