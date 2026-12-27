package com.nascent.syncbridge.ui

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.TextAutoSize
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/**
 * A few choices of which one holds, in the Material theme: Material's joined buttons. The chosen
 * one is filled and round, and carries a tick while there's room for one, so it never rests on
 * colour alone. With large text they're below each other, or where they [shrink], the words get
 * smaller before one would break, and they stay beside each other. A screen reader reads each as
 * one of a group, chosen or not, in the [role] it's given.
 */
@Composable
fun <T> Segments(
  choices: List<Pair<T, Int>>,
  picked: T?,
  modifier: Modifier = Modifier,
  role: Role = Role.RadioButton,
  shrink: Boolean = false,
  onPick: (T) -> Unit,
) {
  val scheme = MaterialTheme.colorScheme
  val words = choices.map { stringResource(it.second) }
  val hasTick = choices.size < 4 && words.sumOf { it.length } < 22
  val isStacked = isTextLarge(1.3f) && !shrink
  val options = @Composable { room: Modifier ->
    choices.forEachIndexed { at, (choice, _) ->
      val isOn = choice == picked
      val ground by animateColorAsState(if (isOn) scheme.primary else scheme.secondaryContainer, Motion.tint, label = "ground")
      val ink by animateColorAsState(if (isOn) scheme.onPrimary else scheme.onSecondaryContainer, Motion.tint, label = "ink")
      // Round where the row ends and where it's chosen, nearly square where it meets its neighbour.
      val before by animateDpAsState(if (isOn || at == 0) 24.dp else 8.dp, Motion.corner, label = "before")
      val after by animateDpAsState(if (isOn || at == choices.lastIndex) 24.dp else 8.dp, Motion.corner, label = "after")
      val shape = if (isStacked) RoundedCornerShape(before, before, after, after) else RoundedCornerShape(before, after, after, before)
      Row(
        room
          .clip(shape)
          .background(ground)
          .selectable(isOn, role = role) { onPick(choice) }
          .heightIn(min = 48.dp)
          .padding(8.dp, 6.dp),
        Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally),
        Alignment.CenterVertically,
      ) {
        if (isOn && hasTick) Icon(Icons.Check, null, Modifier.size(18.dp), ink)
        if (shrink) {
          BasicText(
            words[at],
            Modifier.weight(1f, fill = false),
            style = MaterialTheme.typography.labelLarge.copy(color = ink, textAlign = TextAlign.Center),
            maxLines = 1,
            softWrap = false,
            autoSize = TextAutoSize.StepBased(minFontSize = 8.sp, maxFontSize = 14.sp, stepSize = .5.sp),
          )
        } else {
          Text(words[at], Modifier.weight(1f, fill = false), color = ink, style = MaterialTheme.typography.labelLarge, textAlign = TextAlign.Center)
        }
      }
    }
  }
  if (isStacked) {
    Column(modifier.fillMaxWidth().selectableGroup(), Arrangement.spacedBy(2.dp)) { options(Modifier.fillMaxWidth()) }
  } else {
    // All as tall as the one with the most lines.
    Row(modifier.fillMaxWidth().height(IntrinsicSize.Min).selectableGroup(), Arrangement.spacedBy(2.dp)) { options(Modifier.weight(1f).fillMaxHeight()) }
  }
}
