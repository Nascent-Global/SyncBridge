package com.nascent.syncbridge.remote

import android.view.InputDevice
import androidx.activity.compose.LocalActivity
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.indication
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.PressInteraction
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.systemGestureExclusion
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.TextAutoSize
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.changedToUpIgnoreConsumed
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChanged
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.LifecycleResumeEffect
import com.nascent.syncbridge.MainActivity
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Press
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.link.Remote
import com.nascent.syncbridge.ui.AwayNote
import com.nascent.syncbridge.ui.ComputerChip
import com.nascent.syncbridge.ui.Detail
import com.nascent.syncbridge.ui.Heading
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.Segments
import com.nascent.syncbridge.ui.Toggle
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.press
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.isMaterial
import kotlinx.coroutines.delay

internal enum class Mode(val title: Int) { Trackpad(R.string.trackpad), Slides(R.string.slides), Media(R.string.media) }

/** The ones that work with this computer. "Media" needs its keys. */
internal fun modes(takesMedia: Boolean) = Mode.entries.filter { it != Mode.Media || takesMedia }

/** What's under the modes. */
internal enum class Shown { Nothing, Controls, Waiting, Away, NoAnswer, NotAllowed, Asked, SaidNo, Unanswered, TooOld, Ended }

/**
 * What to show after [before]. The computer mostly answers within a moment, and something that comes
 * and goes in that moment would only flicker. So until it's known, words stay, and in the place of
 * the controls there's nothing: they're only there when they work. A wait is said once it [isLong].
 */
internal fun shown(before: Shown, remote: Remote, reach: Reach, isLong: Boolean) = when {
  remote == Remote.On -> Shown.Controls
  reach == Reach.Away -> Shown.Away
  remote == Remote.NotAllowed -> Shown.NotAllowed
  remote == Remote.Asked -> Shown.Asked
  remote == Remote.SaidNo -> Shown.SaidNo
  remote == Remote.Unanswered -> Shown.Unanswered
  remote == Remote.TooOld -> Shown.TooOld
  remote == Remote.NoAnswer -> Shown.NoAnswer
  remote == Remote.Ended -> Shown.Ended
  // Closed while the app isn't in front. Nobody is waiting then, and coming back mustn't start with it.
  isLong && (remote != Remote.Off || reach != Reach.Here) -> Shown.Waiting
  before == Shown.Controls -> Shown.Nothing
  else -> before
}

/** How long an answer may take before the screen says what it's waiting for. */
private const val SOON = 1_000L

/**
 * The phone as a trackpad, as a clicker for slides, or for what plays there. The app shows it in the dark look always, so
 * that it doesn't light up a room.
 *
 * The remote is open for exactly as long as this [isInUse] and in front: not while it fades out, not
 * in the background, and not once the screen is off or locked.
 */
@Composable
fun RemoteScreen(bridge: Bridge, reach: Reach, isInUse: Boolean, onSettings: () -> Unit) {
  val look = LocalLook.current
  var picked by rememberSaveable { mutableStateOf(Mode.Trackpad) }
  val modes = modes(bridge.takesMedia)
  val mode = picked.takeIf { it in modes } ?: Mode.Trackpad
  // When the first slide was turned. It goes on while someone looks at the trackpad in between.
  var since by rememberSaveable { mutableStateOf<Long?>(null) }
  // The switch on Trackpad stays as it was set, and the held circle on Slides adds to it.
  var wantsSpot by rememberSaveable { mutableStateOf(false) }
  var isPointing by remember { mutableStateOf(false) }
  val hand = remember(bridge) { Hand(bridge) }
  val pad = remember(hand) { Pad(hand) }
  val isHere = bridge.reach == Reach.Here
  val isOn = bridge.remote == Remote.On

  LifecycleResumeEffect(bridge, isInUse, isHere) {
    val isOpen = isInUse && isHere
    if (isOpen) bridge.openRemote()
    onPauseOrDispose {
      pad.lost()
      hand.letGo()
      if (isOpen) bridge.closeRemote()
    }
  }
  LaunchedEffect(bridge.remote) {
    if (bridge.remote != Remote.On) {
      pad.lost()
      hand.letGo()
    }
    if (bridge.remote == Remote.On) hand.keepHolding(::delay)
    if (bridge.remote == Remote.Lost) {
      delay(SOON)
      // Looked at again: by now the screen can be gone, and nothing opens without it.
      if (bridge.remote == Remote.Lost && bridge.reach == Reach.Here) bridge.openRemote()
    }
  }
  var isLong by remember(bridge.remote) { mutableStateOf(false) }
  LaunchedEffect(bridge.remote) {
    delay(SOON)
    isLong = true
  }
  val view = LocalView.current
  val turn = { what: Press ->
    if (since == null) since = System.currentTimeMillis()
    hand.tap(what)
    Touch.PastThePoint.play(view)
  }
  if (mode == Mode.Slides && isOn && isInUse) {
    VolumeKeys { isUp -> turn(if (isUp) Press.Next else Press.Back) }
    StaysOn()
  }
  // The computer puts it out when the remote closes, so it's said again whenever that opens.
  val spot = (wantsSpot || isPointing) && bridge.showsSpot
  var isSpotOn by remember(isOn) { mutableStateOf(false) }
  LaunchedEffect(isOn, spot) {
    if (isOn && spot != isSpotOn) {
      bridge.showSpot(spot)
      isSpotOn = spot
    }
  }
  // The phone's keyboard is only up while what it types can go somewhere.
  var wantsToType by remember { mutableStateOf(false) }
  val isTyping = wantsToType && isInUse && isOn && mode == Mode.Trackpad && bridge.takesText
  LaunchedEffect(isTyping) { if (!isTyping) wantsToType = false }
  val showing = remember(bridge) { mutableListOf(Shown.Nothing) }
  // While it fades out it stays as it is.
  if (isInUse) showing[0] = shown(showing[0], bridge.remote, reach, isLong)

  Column(Modifier.fillMaxSize().then(if (isTyping) Modifier.aboveKeyboard() else Modifier)) {
    ComputerChip(bridge, reach, onSettings)
    // While typing there's little room, and it belongs to the pad.
    AnimatedVisibility(!isTyping, enter = expandVertically(Motion.grow) + fadeIn(Motion.fade), exit = shrinkVertically(Motion.grow) + fadeOut(Motion.fade)) {
      // In Material the parts are Material's joined buttons. Their words get smaller before one would break, as here.
      if (isMaterial) {
        Segments(modes.map { it to it.title }, mode, Modifier.padding(start = 16.dp, end = 16.dp, top = 4.dp, bottom = 12.dp), Role.Tab, shrink = true) { picked = it }
        return@AnimatedVisibility
      }
      Row(
      Modifier.padding(horizontal = 24.dp, vertical = 12.dp).fillMaxWidth().background(look.soft, CircleShape).padding(4.dp).selectableGroup(),
    ) {
      for (choice in modes) {
        val isPicked = choice == mode
        Box(
          Modifier
            .weight(1f)
            .clip(CircleShape)
            .background(if (isPicked) look.fill else Color.Transparent)
            .selectable(isPicked, role = Role.Tab) { picked = choice }
            .heightIn(min = 48.dp),
          Alignment.Center,
        ) {
          // With large text the words get smaller before one would break in the middle.
          BasicText(
            stringResource(choice.title),
            Modifier.padding(horizontal = 4.dp),
            style = MaterialTheme.typography.bodyLarge.copy(color = if (isPicked) look.onFill else look.text, fontWeight = FontWeight.Medium),
            maxLines = 1,
            softWrap = false,
            autoSize = TextAutoSize.StepBased(minFontSize = 8.sp, maxFontSize = 16.sp, stepSize = .5.sp),
          )
        }
      }
    } }
    AnimatedContent(
      showing[0],
      Modifier.weight(1f),
      transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
      label = "remote",
    ) { now ->
      when {
        now == Shown.Nothing -> Box(Modifier.fillMaxSize())
        now != Shown.Controls -> Words(now, bridge)
        mode == Mode.Trackpad -> Trackpad(pad, hand, bridge, isTyping, wantsSpot, { wantsSpot = it }) { wantsToType = it }
        mode == Mode.Slides -> Slides(bridge, bridge.computer?.name.orEmpty(), since, { since = null }, { isPointing = it }, turn)
        else -> MediaControls(bridge, bridge.computer?.name.orEmpty())
      }
    }
  }
}

/** While this is there and in front, the phone's volume keys do [act] instead of changing its own volume. */
@Composable
internal fun VolumeKeys(act: (isUp: Boolean) -> Unit) {
  val activity = LocalActivity.current as? MainActivity
  val now by rememberUpdatedState(act)
  LifecycleResumeEffect(activity) {
    val mine = { isUp: Boolean -> now(isUp) }
    activity?.onVolume = mine
    // Going from one mode to another, the next one may have them already.
    onPauseOrDispose { if (activity?.onVolume === mine) activity.onVolume = null }
  }
}

/** The phone doesn't go to sleep in the middle of a talk. */
@Composable
private fun StaysOn() {
  val view = LocalView.current
  LifecycleResumeEffect(view) {
    view.keepScreenOn = true
    onPauseOrDispose { view.keepScreenOn = false }
  }
}

/** Why there's nothing to control right now, and what to do about it, in the place of the controls. */
@Composable
private fun Words(shown: Shown, bridge: Bridge) {
  val look = LocalLook.current
  val name = bridge.computer?.name.orEmpty()
  // In Material it's a frame with nothing in it but the words: there's no pad that could be taken for one that works.
  val frame = if (isMaterial) {
    Modifier.border(1.5.dp, MaterialTheme.colorScheme.outline, RoundedCornerShape(28.dp)).clip(RoundedCornerShape(28.dp))
  } else {
    Modifier.clip(RoundedCornerShape(28.dp)).background(look.faint)
  }
  Column(
    Modifier
      .fillMaxSize()
      .padding(start = 16.dp, end = 16.dp, bottom = 16.dp)
      .then(frame)
      .verticalScroll(rememberScrollState())
      .padding(if (isMaterial) 24.dp else 20.dp)
      .semantics { liveRegion = LiveRegionMode.Polite },
    Arrangement.Center,
    Alignment.CenterHorizontally,
  ) {
    when (shown) {
      Shown.Nothing, Shown.Controls -> Unit
      Shown.Waiting -> Heading(stringResource(if (bridge.reach == Reach.Here) R.string.waiting_for else R.string.looking_for, name))
      Shown.Away -> AwayNote(bridge)
      Shown.NoAnswer -> AwayNote(bridge, onAgain = bridge::openRemote)
      Shown.NotAllowed -> Ask(R.string.remote_not_allowed, R.string.remote_ask, name, bridge)
      Shown.Asked -> Heading(stringResource(R.string.remote_asked, name))
      Shown.SaidNo -> Ask(R.string.remote_said_no, R.string.remote_ask_again, name, bridge)
      Shown.Unanswered -> Ask(R.string.remote_unanswered, R.string.remote_ask_again, name, bridge)
      Shown.TooOld -> Heading(stringResource(R.string.remote_too_old, name))
      Shown.Ended -> Ask(R.string.remote_ended, R.string.remote_ask, name, bridge)
    }
  }
}

/**
 * Why it isn't allowed right now, and the button that asks for it. One tap is one question on the
 * computer called [name]. While no question would get through, the button is off, and a line says so.
 */
@Composable
private fun Ask(why: Int, button: Int, name: String, bridge: Bridge) {
  Heading(stringResource(why, name))
  // Its room stays when it goes, so that nothing jumps.
  val line = if (bridge.canAskRemote) Modifier.alpha(0f).clearAndSetSemantics {} else Modifier
  Detail(stringResource(R.string.remote_ask_soon), line.padding(top = 8.dp))
  PillButton(stringResource(button, name), Modifier.padding(top = 16.dp), isOn = bridge.canAskRemote, onClick = bridge::askRemote)
}

/**
 * A surface that shows where your finger is, and two buttons under it. If the computer can type, a
 * third one brings up the phone's keyboard. While that's up, the line that's typed stands beside it.
 */
@Composable
private fun Trackpad(
  pad: Pad,
  hand: Hand,
  bridge: Bridge,
  isTyping: Boolean,
  hasSpot: Boolean,
  onSpot: (Boolean) -> Unit,
  onType: (Boolean) -> Unit,
) {
  val look = LocalLook.current
  val view = LocalView.current
  // Where the fingers are. Only read while drawing, so a movement draws and does nothing else.
  val finger = remember { mutableStateOf<Offset?>(null) }
  val isTouched by remember { derivedStateOf { finger.value != null } }
  // Each hint stays until it was done once.
  var hasMoved by rememberSaveable { mutableStateOf(false) }
  var hasScrolled by rememberSaveable { mutableStateOf(false) }
  // Android saves touches up for the next frame otherwise, and the pointer would trail behind.
  DisposableEffect(view) {
    view.requestUnbufferedDispatch(InputDevice.SOURCE_CLASS_POINTER)
    onDispose { view.requestUnbufferedDispatch(InputDevice.SOURCE_CLASS_NONE) }
  }
  val material = isMaterial
  val scheme = MaterialTheme.colorScheme
  Column(Modifier.fillMaxSize().padding(start = 16.dp, end = 16.dp, bottom = 16.dp), Arrangement.spacedBy(if (material) 8.dp else 10.dp)) {
    // The pad, in the room it's given. In Material a strip for scrolling stands beside it.
    val surface = @Composable { room: Modifier -> Box(
      room
        // Or a swipe that begins at the side would leave the screen instead.
        .systemGestureExclusion()
        // In Material the pad and its strip are rounded together, by what's around them.
        .clip(if (material) RectangleShape else RoundedCornerShape(28.dp))
        .background(look.faint)
        .pointerInput(pad) {
          try {
            awaitPointerEventScope {
              while (true) {
                val changes = awaitPointerEvent().changes
                val down = changes.filter { it.pressed }
                // The phone takes a touch away by calling it used already. That's not a tap.
                if (changes.any { it.changedToUpIgnoreConsumed() && it.isConsumed }) pad.lost()
                else pad.touch(down.map { Finger(it.id.value, it.position.x / density, it.position.y / density) }, changes.first().uptimeMillis)
                finger.value = down.firstOrNull()?.position
                if (changes.any { it.positionChanged() }) if (down.size == 2) hasScrolled = true else if (down.size == 1) hasMoved = true
                changes.forEach { it.consume() }
              }
            }
          } finally {
            pad.lost()
            finger.value = null
          }
        },
      Alignment.BottomCenter,
    ) {
      Canvas(Modifier.fillMaxSize()) {
        // Dots, so the surface reads as something to touch.
        val step = 32.dp.toPx()
        var y = step
        while (y < size.height) {
          var x = step
          while (x < size.width) {
            drawCircle(if (material) scheme.outlineVariant else look.text.copy(alpha = .16f), 1.5.dp.toPx(), Offset(x, y))
            x += step
          }
          y += step
        }
      }
      Canvas(Modifier.fillMaxSize()) {
        finger.value?.let { at ->
          for ((radius, strength) in listOf(104 to .25f, 72 to .5f, 42 to .95f)) {
            drawCircle(look.accent.copy(alpha = .07f), radius.dp.toPx(), at)
            drawCircle(look.accent.copy(alpha = strength), radius.dp.toPx(), at, style = Stroke(2.dp.toPx()))
          }
        }
      }
      if (!isTouched && !(hasMoved && hasScrolled)) {
        Text(
          stringResource(if (hasMoved) R.string.pad_hint_scroll else if (hasSpot && bridge.showsSpot) R.string.pad_hint_spot else R.string.pad_hint),
          Modifier.padding(start = 16.dp, end = 16.dp, bottom = 22.dp),
          color = look.quiet,
          style = MaterialTheme.typography.bodySmall,
          textAlign = TextAlign.Center,
        )
      }
    } }
    if (material) {
      Row(Modifier.weight(1f).fillMaxWidth().clip(RoundedCornerShape(28.dp))) {
        surface(Modifier.weight(1f).fillMaxHeight())
        ScrollStrip(hand)
      }
    } else {
      surface(Modifier.weight(1f).fillMaxWidth())
    }
    val tall = if (isTyping) 56.dp else 76.dp
    Row(Modifier.fillMaxWidth().height(IntrinsicSize.Min).heightIn(min = tall), Arrangement.spacedBy(if (material) 8.dp else 10.dp)) {
      for ((label, what) in listOf(R.string.pad_click to Press.Click, R.string.pad_right_click to Press.RightClick)) {
        Box(Modifier.weight(1f).fillMaxHeight().heightIn(min = tall).hold(what, hand), Alignment.Center) {
          if (material) {
            // Material's soft button, with its own colour for words.
            Text(stringResource(label), color = scheme.onSecondaryContainer, style = MaterialTheme.typography.titleMedium, textAlign = TextAlign.Center)
          } else {
            Text(stringResource(label), style = MaterialTheme.typography.bodyLarge, textAlign = TextAlign.Center)
          }
        }
      }
    }
    if (bridge.takesText) {
      Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
        if (isTyping) {
          TypedLine(bridge, hand, stringResource(R.string.pad_typed, bridge.computer?.name.orEmpty()), onClose = { onType(false) }, Modifier.weight(1f))
        }
        KeyboardButton(isTyping, if (isTyping) Modifier.width(76.dp) else Modifier.weight(1f)) { onType(!isTyping) }
      }
    }
    // While typing there's no room for it. It stays as it was set.
    if (bridge.showsSpot && !isTyping) SpotSwitch(hasSpot, bridge.computer?.name.orEmpty(), onSpot)
  }
}

/** The other way to the spot, for anyone who can't hold and turn, and for phones that can't tell how they're turned. */
@Composable
private fun SpotSwitch(isOn: Boolean, name: String, onChange: (Boolean) -> Unit) {
  val look = LocalLook.current
  Row(
    Modifier
      .fillMaxWidth()
      .clip(RoundedCornerShape(24.dp))
      // In Material it's a tile, on the ground the tiles of Media have, where the switch's line shows.
      .background(if (isMaterial) MaterialTheme.colorScheme.surfaceContainerHigh else look.soft)
      .toggleable(isOn, role = Role.Switch, onValueChange = onChange)
      .heightIn(min = 56.dp)
      .padding(start = 18.dp, end = 14.dp, top = 8.dp, bottom = 8.dp),
    Arrangement.spacedBy(14.dp),
    Alignment.CenterVertically,
  ) {
    Column(Modifier.weight(1f)) {
      Text(stringResource(R.string.spot), fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
      Text(if (isOn) stringResource(R.string.spot_on, name) else stringResource(R.string.spot_off), color = look.quiet, style = MaterialTheme.typography.bodySmall)
    }
    Toggle(isOn)
  }
}

/** Brings up the phone's keyboard, or puts it away. While it's up there's only room for the icon, in violet because it's on. */
@Composable
private fun KeyboardButton(isOpen: Boolean, modifier: Modifier, onClick: () -> Unit) {
  val look = LocalLook.current
  val name = stringResource(R.string.pad_keyboard)
  val state = stringResource(if (isOpen) R.string.pad_keyboard_open else R.string.pad_keyboard_closed)
  Row(
    modifier.press(RoundedCornerShape(24.dp), look.soft, onClick = onClick).heightIn(min = 56.dp).padding(horizontal = 16.dp, vertical = 8.dp).semantics {
      if (isOpen) contentDescription = name
      stateDescription = state
    },
    Arrangement.spacedBy(10.dp, Alignment.CenterHorizontally),
    Alignment.CenterVertically,
  ) {
    if (isMaterial) {
      val ink = MaterialTheme.colorScheme.onSecondaryContainer
      Icon(Icons.Keyboard, null, Modifier.size(24.dp), if (isOpen) look.accent else ink)
      if (!isOpen) Text(name, color = ink, style = MaterialTheme.typography.titleMedium, textAlign = TextAlign.Center)
    } else {
      Icon(Icons.Keyboard, null, Modifier.size(24.dp), if (isOpen) look.accent else look.text)
      if (!isOpen) Text(name, style = MaterialTheme.typography.bodyLarge, textAlign = TextAlign.Center)
    }
  }
}

/**
 * A button that's down on the computer for exactly as long as a finger is on it, also when that
 * finger slides off its edge. A screen reader presses and releases it at once.
 */
@Composable
private fun Modifier.hold(what: Press, hand: Hand): Modifier {
  val look = LocalLook.current
  val source = remember { MutableInteractionSource() }
  val isPressed by source.collectIsPressedAsState()
  val size by animateFloatAsState(if (isPressed && !Motion.isStill) .96f else 1f, Motion.fade, label = "hold")
  return graphicsLayer { scaleX = size; scaleY = size }
    .clip(RoundedCornerShape(24.dp))
    .background(look.soft)
    .indication(source, ripple())
    .semantics(mergeDescendants = true) {
      role = Role.Button
      onClick {
        hand.tap(what)
        true
      }
    }
    .pointerInput(what, hand) {
      awaitEachGesture {
        val finger = awaitFirstDown().also { it.consume() }
        val press = PressInteraction.Press(finger.position)
        source.tryEmit(press)
        hand.press(what)
        try {
          do {
            val change = awaitPointerEvent().changes.firstOrNull { it.id == finger.id }
            change?.consume()
          } while (change?.pressed == true)
        } finally {
          // Also when the phone takes the finger away, or the screen goes.
          hand.release(what)
          source.tryEmit(PressInteraction.Release(press))
        }
      }
    }
}
