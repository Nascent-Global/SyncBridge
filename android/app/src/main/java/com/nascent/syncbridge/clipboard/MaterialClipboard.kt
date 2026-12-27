package com.nascent.syncbridge.clipboard

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.ui.FlatHandset
import com.nascent.syncbridge.ui.FlatLaptop
import com.nascent.syncbridge.ui.IconForm
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.MaterialIconButton
import com.nascent.syncbridge.ui.isTextLarge

// Clipboard in the Material theme. What the list holds and what each button does is in
// ClipboardScreen.kt, for both themes. Here is how the cards, the two icons on top and the empty
// screen look.

/**
 * The two icons on top of Clipboard. Sync has a soft ground while it's on and only a line around it
 * while it's off, so on and off don't rest on colour alone, and a screen reader reads it as a
 * switch. Clear can't be pressed while there's nothing to clear.
 */
@Composable
internal fun MaterialTools(syncs: Boolean, sync: String, canClear: Boolean, onSync: (Boolean) -> Unit, onClear: () -> Unit) {
  val scheme = MaterialTheme.colorScheme
  Box(
    Modifier.size(48.dp).clip(CircleShape).toggleable(syncs, role = Role.Switch, onValueChange = onSync).semantics { contentDescription = sync },
    Alignment.Center,
  ) {
    Box(
      Modifier
        .size(40.dp)
        .background(if (syncs) scheme.secondaryContainer else scheme.surface, CircleShape)
        .then(if (syncs) Modifier else Modifier.border(1.dp, scheme.outline, CircleShape)),
      Alignment.Center,
    ) {
      Icon(Icons.Sync, null, Modifier.size(22.dp), if (syncs) scheme.onSecondaryContainer else scheme.onSurfaceVariant)
    }
  }
  MaterialIconButton(Icons.Trash, stringResource(R.string.clip_clear), isOn = canClear, onClick = onClear)
}

/**
 * One thing that was copied, as a card. One from the [computer] has the computer's colour, and one
 * from this phone is grey. The time stands above the words, and says to a screen reader which
 * device it's from. [actions] is what can be done with it, at the end, or below when the text is large.
 */
@Composable
internal fun MaterialCard(
  computer: String?,
  time: String,
  text: String?,
  problem: String?,
  inside: (@Composable () -> Unit)?,
  below: (@Composable () -> Unit)?,
  actions: @Composable () -> Unit,
) {
  val scheme = MaterialTheme.colorScheme
  val (ground, ink) = if (computer != null) scheme.primaryContainer to scheme.onPrimaryContainer else scheme.surfaceContainerHigh to scheme.onSurface
  val from = if (computer != null) stringResource(R.string.clip_from_computer, computer) else stringResource(R.string.clip_from_phone)
  val words = @Composable {
    Text(
      time,
      Modifier.semantics { contentDescription = "$from, $time" },
      color = if (computer != null) ink else scheme.onSurfaceVariant,
      style = MaterialTheme.typography.bodyMedium,
    )
    inside?.invoke()
    if (text != null) Text(text, maxLines = 5, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.bodyLarge)
    if (problem != null) {
      Text(problem, Modifier.padding(top = 4.dp).semantics { liveRegion = LiveRegionMode.Polite }, style = MaterialTheme.typography.bodyMedium)
    }
    below?.invoke()
  }
  val card = Modifier.fillMaxWidth().clip(RoundedCornerShape(20.dp)).background(ground).padding(start = 16.dp, end = 8.dp, top = 12.dp, bottom = 12.dp)
  // Everything on the card is in the card's own colour for words.
  CompositionLocalProvider(LocalContentColor provides ink) {
    if (isTextLarge(1.6f)) {
      Column(card) {
        Column(Modifier.padding(end = 8.dp)) { words() }
        Row(Modifier.fillMaxWidth(), Arrangement.End) { actions() }
      }
    } else {
      Row(card, Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
        Column(Modifier.weight(1f)) { words() }
        actions()
      }
    }
  }
}

/** Sends what's on a card. It's filled, because it's yours to press. While it can't be pressed it has no filling, only a line, and a screen reader says so. */
@Composable
internal fun MaterialSend(label: String, isOn: Boolean, onClick: () -> Unit) =
  MaterialIconButton(Icons.Send, label, form = if (isOn) IconForm.Filled else IconForm.Outlined, isOn = isOn, fades = false, onClick = onClick)

/** Copies what's on one of the computer's cards. */
@Composable
internal fun MaterialCopy(label: String, onClick: () -> Unit) =
  MaterialIconButton(Icons.Copy, label, form = IconForm.Outlined, ink = MaterialTheme.colorScheme.onPrimaryContainer, onClick = onClick)

/** The two devices with a note between them, on a ground with round ends, for as long as nothing was copied. A screen reader has the words under it. */
@Composable
internal fun MaterialBetween() {
  val scheme = MaterialTheme.colorScheme
  Row(
    Modifier.size(264.dp, 169.dp).background(scheme.surfaceContainer, CircleShape).clearAndSetSemantics {},
    Arrangement.spacedBy(14.dp, Alignment.CenterHorizontally),
    Alignment.CenterVertically,
  ) {
    FlatLaptop(104.dp)
    Box(Modifier.size(34.dp, 26.dp).background(scheme.tertiaryContainer, RoundedCornerShape(8.dp)))
    FlatHandset(72.dp)
  }
}
