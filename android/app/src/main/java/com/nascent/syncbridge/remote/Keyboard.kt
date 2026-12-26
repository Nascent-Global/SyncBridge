package com.nascent.syncbridge.remote

import android.view.View
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import android.view.inputmethod.InputConnectionWrapper
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.isImeVisible
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.InputTransformation
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.autofill.ContentDataType
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isCtrlPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.findRootCoordinates
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.InterceptPlatformTextInput
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.PlatformTextInputInterceptor
import androidx.compose.ui.platform.PlatformTextInputMethodRequest
import androidx.compose.ui.semantics.contentDataType
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.offset
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.theme.LocalLook
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.delay

/** How long the keyboard has to be gone before that means it was closed. */
private const val BLINK = 250L

private sealed interface Step {
  class Holds(val text: String) : Step
  class Enter(val line: String) : Step
  data object EraseBefore : Step
  data object StartOver : Step
}

/**
 * The line that's being typed, and what of it is on the computer. It lives only while the keyboard is
 * open, and only in memory: it isn't saved with the screen, and Enter, a click or closing empties it.
 */
@OptIn(ExperimentalFoundationApi::class)
internal class Typing(bridge: Bridge) {
  val field = TextFieldState()
  private val typist = Typist(bridge::type, bridge::erase)

  /** What happened in the field, in that order. Each waits until the one before it went. */
  private val steps = Channel<Step>(Channel.UNLIMITED)

  /** Hears every change the keyboard makes, right as it happens. A finished line leaves the field at once. */
  val watch = InputTransformation {
    val text = asCharSequence().toString()
    val (line, rest) = lines(text)
    if (line != null) {
      steps.trySend(Step.Enter(line))
      replace(0, text.length - rest.length, "")
    }
    if (line == null || rest.isNotEmpty()) steps.trySend(Step.Holds(rest))
  }

  fun eraseBefore() {
    steps.trySend(Step.EraseBefore)
  }

  /**
   * The computer was clicked, so it may be typing somewhere else by now. A correction of what was
   * typed before would erase something there.
   */
  fun startOver() {
    steps.trySend(Step.StartOver)
    if (field.text.isNotEmpty()) field.clearText()
  }

  /** Sends all of it, one after the other. When something doesn't go, the field goes back to what did. */
  suspend fun send(onFailed: () -> Unit) {
    for (step in steps) {
      val went = when (step) {
        is Step.Holds -> typist.become(step.text)
        is Step.Enter -> typist.enter(step.line)
        Step.EraseBefore -> typist.eraseBefore()
        Step.StartOver -> true.also { typist.startOver() }
      }
      if (!went) {
        // What was typed meanwhile was meant to follow this, so it goes too.
        while (true) if ((steps.tryReceive().getOrNull() ?: break) == Step.StartOver) typist.startOver()
        field.setTextAndPlaceCursorAtEnd(typist.sent)
        onFailed()
      }
      if (step !is Step.Holds) field.undoState.clearHistory()
    }
  }
}

/**
 * The field that the phone's keyboard writes into: one line right above it, because that's where
 * a wrongly heard word is noticed, while the text itself is on the computer. It can't be touched, so
 * nothing in it can be selected or copied.
 */
@OptIn(ExperimentalComposeUiApi::class, ExperimentalLayoutApi::class)
@Composable
internal fun TypedLine(bridge: Bridge, hand: Hand, label: String, onClose: () -> Unit, modifier: Modifier = Modifier) {
  val look = LocalLook.current
  val view = LocalView.current
  val keyboard = LocalSoftwareKeyboardController.current
  val typing = remember(bridge) { Typing(bridge) }
  val focus = remember { FocusRequester() }
  val close by rememberUpdatedState(onClose)

  LaunchedEffect(typing) { typing.send { Touch.Failed.play(view) } }
  LaunchedEffect(Unit) {
    focus.requestFocus()
    keyboard?.show()
  }
  DisposableEffect(typing, hand) {
    hand.onPress = typing::startOver
    // Nothing for a password manager to fill in, or to offer to keep.
    val before = view.importantForAutofill
    view.importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS
    onDispose {
      hand.onPress = {}
      view.importantForAutofill = before
      keyboard?.hide()
    }
  }
  // The keyboard can hide itself, and back does it too. Without one on the screen, as with a real one, back closes this.
  val isUp = WindowInsets.isImeVisible
  var wasUp by remember { mutableStateOf(false) }
  LaunchedEffect(isUp) {
    if (isUp) wasUp = true
    if (isUp || !wasUp) return@LaunchedEffect
    // Going from one keyboard to another, it's gone for a blink.
    delay(BLINK)
    close()
  }
  BackHandler { close() }

  val interceptor = remember(typing) { asRemote({ typing.field.text.isEmpty() }, typing::eraseBefore) }
  InterceptPlatformTextInput(interceptor) {
    Box(
      modifier
        .heightIn(min = 56.dp)
        .background(look.faint, RoundedCornerShape(24.dp))
        .pointerInput(Unit) { awaitPointerEventScope { while (true) awaitPointerEvent(PointerEventPass.Initial).changes.forEach { it.consume() } } }
        .padding(horizontal = 16.dp, vertical = 8.dp),
      Alignment.CenterStart,
    ) {
      BasicTextField(
        typing.field,
        Modifier
          .fillMaxWidth()
          .focusRequester(focus)
          .semantics {
            contentDescription = label
            contentDataType = ContentDataType.None
          }
          .onPreviewKeyEvent { event ->
            val isCopy = event.key == Key.Copy || event.key == Key.Cut || event.isCtrlPressed && (event.key == Key.C || event.key == Key.X)
            val erasesBefore = event.key == Key.Backspace && typing.field.text.isEmpty()
            if (erasesBefore && event.type == KeyEventType.KeyDown) typing.eraseBefore()
            isCopy || erasesBefore
          },
        inputTransformation = typing.watch,
        textStyle = MaterialTheme.typography.bodyLarge.copy(color = look.text),
        // It corrects like anywhere else. But where this ends up isn't known, so it doesn't begin with a capital.
        keyboardOptions = KeyboardOptions(KeyboardCapitalization.None, autoCorrectEnabled = true, keyboardType = KeyboardType.Text),
        // Not a single line to the keyboard, or it would have "Done" in the place of Enter.
        lineLimits = TextFieldLineLimits.MultiLine(1, 1),
        cursorBrush = SolidColor(look.accent),
      )
    }
  }
}

/**
 * Asks the keyboard not to learn from what's typed. And hears when it erases in an empty field, which
 * the field itself doesn't notice: [onEraseBefore] is for what's on the computer before that.
 */
@OptIn(ExperimentalComposeUiApi::class)
private fun asRemote(isEmpty: () -> Boolean, onEraseBefore: () -> Unit) = PlatformTextInputInterceptor { request, next ->
  next.startInputMethod(
    PlatformTextInputMethodRequest { about ->
      val connection = request.createInputConnection(about)
      about.imeOptions = about.imeOptions or EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING
      Erasing(connection, isEmpty, onEraseBefore)
    },
  )
}

private class Erasing(to: InputConnection, private val isEmpty: () -> Boolean, private val onEraseBefore: () -> Unit) :
  InputConnectionWrapper(to, false) {
  private fun isBefore(length: Int) = (length > 0 && isEmpty()).also { if (it) onEraseBefore() }

  override fun deleteSurroundingText(beforeLength: Int, afterLength: Int) =
    isBefore(beforeLength) || super.deleteSurroundingText(beforeLength, afterLength)

  override fun deleteSurroundingTextInCodePoints(beforeLength: Int, afterLength: Int) =
    isBefore(beforeLength) || super.deleteSurroundingTextInCodePoints(beforeLength, afterLength)
}

/** Ends above the phone's keyboard, wherever on the screen this is: the keyboard already covers what's below it. */
@Composable
internal fun Modifier.aboveKeyboard(): Modifier {
  val ime = WindowInsets.ime
  var below by remember { mutableIntStateOf(0) }
  return onGloballyPositioned { below = (it.findRootCoordinates().size.height - it.positionInRoot().y - it.size.height).toInt() }
    .layout { content, room ->
      val covered = (ime.getBottom(this) - below).coerceAtLeast(0)
      val placed = content.measure(room.offset(vertical = -covered))
      layout(placed.width, placed.height + covered) { placed.place(0, 0) }
    }
}
