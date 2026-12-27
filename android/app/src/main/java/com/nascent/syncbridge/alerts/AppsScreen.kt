package com.nascent.syncbridge.alerts

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.AlertChoices
import com.nascent.syncbridge.ui.GroupItem
import com.nascent.syncbridge.ui.Hairline
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.InPlainSight
import com.nascent.syncbridge.ui.MaterialIconButton
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.RoundButton
import com.nascent.syncbridge.ui.SwitchLine
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.isMaterial
import java.text.Normalizer

/** How high each row is, also before anything is in it. */
private const val ROW = 64

/** The apps whose name has what was typed in it, in the same order. Capitals and accents don't matter. */
internal fun matching(apps: List<App>, typed: String): List<App> {
  val looked = plain(typed.trim())
  return if (looked.isEmpty()) apps else apps.filter { looked in plain(it.name) }
}

/** "Café" and "cafe" are the same here. */
private fun plain(words: String) = Normalizer.normalize(words, Normalizer.Form.NFD).replace(Regex("\\p{Mn}+"), "").lowercase()

/** Which apps may ring on the computer, on a page of its own: a field to search them, and one switch for each. */
@Composable
fun AppsScreen(onBack: () -> Unit) {
  InPlainSight()
  val look = LocalLook.current
  val context = LocalContext.current
  val choices = remember { AlertChoices(context) }
  var quiet by remember { mutableStateOf(choices.quiet) }
  var typed by rememberSaveable { mutableStateOf("") }
  // They're there from before. This only looks for what's new, and gets the icons further down.
  LaunchedEffect(Unit) { PhoneApps.look(context, everyone = true) }
  val all = PhoneApps.all
  val found = remember(all, typed) { all?.let { matching(it, typed) } }

  // In Material the apps are one group of rows, with a little room between them and less at the sides.
  val material = isMaterial
  val side = if (material) 16.dp else 24.dp
  Column(Modifier.fillMaxSize().statusBarsPadding().imePadding()) {
    if (material) {
      Row(Modifier.padding(horizontal = 4.dp).heightIn(min = 64.dp), Arrangement.spacedBy(4.dp), Alignment.CenterVertically) {
        MaterialIconButton(Icons.Back, stringResource(R.string.back), ink = MaterialTheme.colorScheme.onSurface, onClick = onBack)
        Text(stringResource(R.string.alerts_apps), Modifier.semantics { heading() }, style = MaterialTheme.typography.titleLarge)
      }
    } else {
      Row(Modifier.padding(start = 12.dp, top = 8.dp).heightIn(min = 52.dp), Arrangement.spacedBy(4.dp), Alignment.CenterVertically) {
        RoundButton(Icons.Back, stringResource(R.string.back), 48.dp, Color.Transparent, look.text, onClick = onBack)
        Text(stringResource(R.string.alerts_apps), Modifier.semantics { heading() }, style = MaterialTheme.typography.labelLarge)
      }
    }
    Search(typed, Modifier.padding(start = side, end = side, top = 4.dp, bottom = if (material) 16.dp else 8.dp)) { typed = it }
    LazyColumn(Modifier.weight(1f).fillMaxWidth().padding(horizontal = side), verticalArrangement = Arrangement.spacedBy(if (material) 2.dp else 0.dp)) {
      when {
        // Only on a slow phone, for a moment: rows of the real shape, so that nothing jumps.
        found == null -> items(8) { GroupItem(it == 0, it == 7) { Standing(it) } }
        found.isEmpty() -> item {
          Text(
            stringResource(R.string.alerts_no_app, typed.trim()),
            Modifier.fillMaxWidth().padding(vertical = 20.dp).semantics { liveRegion = LiveRegionMode.Polite },
            color = look.quiet,
            style = MaterialTheme.typography.bodyLarge,
          )
        }
        else -> itemsIndexed(found, key = { _, app -> app.id }) { at, app ->
          GroupItem(at == 0, at == found.lastIndex) {
            AppLine(app, rings = app.id !in quiet) { mayRing ->
              quiet = if (mayRing) quiet - app.id else quiet + app.id
              choices.quiet = quiet
            }
          }
        }
      }
      item { Box(Modifier.navigationBarsPadding()) }
    }
  }
}

/** Filters with every letter. */
@Composable
private fun Search(typed: String, modifier: Modifier, onType: (String) -> Unit) {
  val look = LocalLook.current
  if (isMaterial) return MaterialSearch(typed, modifier, onType)
  val words = stringResource(R.string.alerts_search)
  BasicTextField(
    typed,
    onType,
    modifier.fillMaxWidth().semantics { contentDescription = words },
    singleLine = true,
    textStyle = MaterialTheme.typography.bodyLarge.copy(color = look.text),
    cursorBrush = SolidColor(look.accent),
  ) { field ->
    Box(Modifier.fillMaxWidth().background(look.soft, CircleShape).heightIn(min = 56.dp).padding(horizontal = 24.dp, vertical = 8.dp), Alignment.CenterStart) {
      if (typed.isEmpty()) Text(words, Modifier.clearAndSetSemantics {}, color = look.quiet, style = MaterialTheme.typography.bodyLarge)
      field()
    }
  }
}

/** One app and its switch. Only what changed is drawn again: this row when its icon comes or its switch flips, not the others. */
@Composable
private fun AppLine(app: App, rings: Boolean, onChange: (Boolean) -> Unit) =
  SwitchLine(app.name, null, rings, height = ROW.dp, front = { AppIcon(app) }, onChange = onChange)

/** The app's icon. Until it's in, its place holds the first letter, so nothing moves when it comes. */
@Composable
private fun AppIcon(app: App) {
  val look = LocalLook.current
  val icon = app.icon
  // One that's there already is simply there, also while scrolling.
  val share by animateFloatAsState(if (icon != null) 1f else 0f, Motion.fade, label = "icon")
  Box(Modifier.size(ICON.dp).clearAndSetSemantics {}, Alignment.Center) {
    if (share < 1f) {
      // In Material the letter has the soft button's colours.
      val ink = if (isMaterial) MaterialTheme.colorScheme.onSecondaryContainer else look.quiet
      Box(Modifier.fillMaxSize().alpha(1 - share).background(look.soft, CircleShape), Alignment.Center) {
        Text(app.name.take(1).uppercase(), color = ink, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
      }
    }
    if (icon != null) Image(icon, null, Modifier.fillMaxSize().alpha(share))
  }
}

/** Stands where a row will be, in its shape. */
@Composable
private fun Standing(index: Int) {
  val look = LocalLook.current
  if (isMaterial) {
    // The same shape on a row's ground, in the grey of what's off.
    val scheme = MaterialTheme.colorScheme
    Row(
      Modifier.clearAndSetSemantics {}.height(ROW.dp).fillMaxWidth().background(scheme.surfaceContainer).padding(horizontal = 16.dp),
      Arrangement.spacedBy(16.dp),
      Alignment.CenterVertically,
    ) {
      Box(Modifier.size(ICON.dp).background(scheme.surfaceContainerHighest, CircleShape))
      Box(Modifier.weight(1f)) { Box(Modifier.size((70 + index * 37 % 70).dp, 12.dp).background(scheme.surfaceContainerHighest, CircleShape)) }
      Box(Modifier.size(52.dp, 32.dp).background(scheme.surfaceContainerHighest, CircleShape))
    }
    return
  }
  Column(Modifier.clearAndSetSemantics {}) {
    Row(Modifier.height(ROW.dp).fillMaxWidth(), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
      Box(Modifier.size(ICON.dp).background(look.soft, CircleShape))
      Box(Modifier.weight(1f)) { Box(Modifier.size((70 + index * 37 % 70).dp, 12.dp).background(look.soft, CircleShape)) }
      Box(Modifier.size(52.dp, 32.dp).background(look.soft, CircleShape))
    }
    Hairline()
  }
}
