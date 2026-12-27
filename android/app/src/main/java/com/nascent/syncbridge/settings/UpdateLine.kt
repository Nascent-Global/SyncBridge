package com.nascent.syncbridge.settings

import android.widget.Toast
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.openInBrowser
import com.nascent.syncbridge.ui.Line
import com.nascent.syncbridge.ui.PillButton
import kotlinx.coroutines.launch

/**
 * "Check for updates", under the line that says which [version] this is. Nothing is asked before it's
 * pressed. What came of it stays until the page is left, and a screen reader hears each change.
 */
@Composable
internal fun UpdateLine(version: String) {
  val context = LocalContext.current
  val scope = rememberCoroutineScope()
  var update by remember { mutableStateOf<Update>(Update.NotAsked) }
  val ask = {
    // A second tap can come before the row has changed.
    if (update != Update.Asking) {
      update = Update.Asking
      scope.launch { update = askForUpdate(version) }
    }
  }
  val words = wordsFor(update)
  Line(
    stringResource(words.title, words.version?.toString().orEmpty()),
    stringResource(words.detail, version),
    Modifier.semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite },
    height = 70.dp,
    onClick = if (words.press == UpdateWords.Press.Ask) ask else null,
  ) {
    when (words.press) {
      UpdateWords.Press.Ask, UpdateWords.Press.Nothing -> Unit
      UpdateWords.Press.TryAgain -> PillButton(stringResource(R.string.try_again), height = 48.dp, side = 18.dp) { ask() }
      UpdateWords.Press.Open -> PillButton(stringResource(R.string.open), height = 48.dp, side = 18.dp) {
        val version = words.version ?: return@PillButton
        if (!context.openInBrowser(pageOf(version))) Toast.makeText(context, R.string.open_link_nothing, Toast.LENGTH_LONG).show()
      }
    }
  }
}
