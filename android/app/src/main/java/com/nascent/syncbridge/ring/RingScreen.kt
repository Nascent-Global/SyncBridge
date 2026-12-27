package com.nascent.syncbridge.ring

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.Rings
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.ui.CoversTheRest
import com.nascent.syncbridge.ui.Detail
import com.nascent.syncbridge.ui.FlatHandset
import com.nascent.syncbridge.ui.Form
import com.nascent.syncbridge.ui.Handset
import com.nascent.syncbridge.ui.Heading
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.Shaped
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.isMaterial
import kotlinx.coroutines.delay

/**
 * The whole screen while the computer rings this phone: the phone, the rings that mean "calling
 * out", one sentence, and one button. Nothing behind it can be tapped. Going back stops it too.
 */
@Composable
fun RingScreen(bridge: Bridge) {
  val look = LocalLook.current
  CoversTheRest()
  // Kept, so that the name stays while this fades out.
  val name = remember { bridge.computer?.name } ?: bridge.computer.inWords()
  BackHandler(bridge.isRinging) { bridge.stopRinging() }
  if (isMaterial) return MaterialRinging(bridge, name)
  var middle by remember { mutableStateOf(Offset.Zero) }
  Box(Modifier.fillMaxSize().background(look.back).clickable(null, null) {}) {
    if (middle != Offset.Zero) Rings({ middle }, { 1f }) { Float.MAX_VALUE }
    Column(Modifier.fillMaxSize().statusBarsPadding().navigationBarsPadding()) {
      Column(
        Modifier.weight(1f).fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = 26.dp, vertical = 24.dp),
        Arrangement.Center,
        Alignment.CenterHorizontally,
      ) {
        Handset(156.dp, Modifier.onGloballyPositioned { middle = it.localToRoot(Offset(it.size.width / 2f, it.size.height / 2f)) })
        Column(Modifier.padding(top = 100.dp).semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Assertive }, horizontalAlignment = Alignment.CenterHorizontally) {
          Heading(stringResource(R.string.ringing, name))
          val why = bridge.ringsHow.why
          if (why != null) {
            Text(stringResource(why), Modifier.padding(top = 6.dp), fontWeight = FontWeight.Medium, textAlign = TextAlign.Center, style = MaterialTheme.typography.bodyLarge)
          }
          Detail(stringResource(R.string.ringing_detail), Modifier.padding(top = if (why == null) 6.dp else 2.dp))
        }
      }
      PillButton(
        stringResource(R.string.sheet_stop),
        Modifier.padding(start = 24.dp, end = 24.dp, bottom = 32.dp).fillMaxWidth(),
        height = 72.dp,
        style = MaterialTheme.typography.headlineSmall,
        onClick = bridge::stopRinging,
      )
    }
  }
}

/** How long the shape stays one of its two shapes while the phone rings. */
private const val RING_BEAT = 1_600L

/** The shape around the phone while it rings: it goes from one of Material's scalloped shapes to the other and back, beat by beat. */
internal fun ringForm(beat: Int) = if (beat % 2 == 0) Form.Cookie9 else Form.Cookie12

/**
 * The ring screen in the Material theme: the phone in a big shape that changes slowly for as long as
 * it rings, the same sentences, and "Stop". With "Remove animations" the shape stands still.
 */
@Composable
private fun MaterialRinging(bridge: Bridge, name: String) {
  val scheme = MaterialTheme.colorScheme
  var beat by remember { mutableIntStateOf(0) }
  LaunchedEffect(Unit) {
    while (!Motion.isStill) {
      delay(RING_BEAT)
      beat++
    }
  }
  Box(Modifier.fillMaxSize().background(scheme.surface).clickable(null, null) {}) {
    Column(Modifier.fillMaxSize().statusBarsPadding().navigationBarsPadding()) {
      Column(
        Modifier.weight(1f).fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = 24.dp, vertical = 24.dp),
        Arrangement.Center,
        Alignment.CenterHorizontally,
      ) {
        Shaped(ringForm(beat), scheme.primaryContainer, Modifier.size(232.dp), how = Motion.sway) { FlatHandset(132.dp) }
        Column(Modifier.padding(top = 28.dp).semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Assertive }, horizontalAlignment = Alignment.CenterHorizontally) {
          Heading(stringResource(R.string.ringing, name))
          val why = bridge.ringsHow.why
          if (why != null) Text(stringResource(why), Modifier.padding(top = 4.dp), textAlign = TextAlign.Center, style = MaterialTheme.typography.titleMedium)
          Detail(stringResource(R.string.ringing_detail), Modifier.padding(top = if (why == null) 4.dp else 2.dp))
        }
      }
      PillButton(stringResource(R.string.sheet_stop), Modifier.padding(start = 24.dp, end = 24.dp, bottom = 32.dp).fillMaxWidth(), height = 72.dp, onClick = bridge::stopRinging)
    }
  }
}
