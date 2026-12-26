package com.nascent.syncbridge.connect

import android.Manifest
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.RequestPermission
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.LifecycleResumeEffect
import com.nascent.syncbridge.R
import com.nascent.syncbridge.ui.AppName
import com.nascent.syncbridge.ui.Detail
import com.nascent.syncbridge.ui.Heading
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.mix
import com.nascent.syncbridge.ui.theme.Night
import com.nascent.syncbridge.ui.theme.Violet
import kotlin.math.hypot

private enum class Sight { Unknown, Allowed, Refused }

/**
 * Grows out of the round button, which sits at [button]. [open] goes from 0 to 1. The camera only
 * runs while [isOpen], and [onCode] gets the first pairing code that it sees.
 */
@Composable
fun ScanScreen(
  isOpen: Boolean,
  open: () -> Float,
  button: () -> Offset,
  onCode: (String) -> Unit,
  onOpenSettings: () -> Unit,
  onClose: () -> Unit,
) {
  val context = LocalContext.current
  fun mayLook() = context.checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED
  var sight by remember { mutableStateOf(if (mayLook()) Sight.Allowed else Sight.Unknown) }
  val ask = rememberLauncherForActivityResult(RequestPermission()) { sight = if (it) Sight.Allowed else Sight.Refused }
  LaunchedEffect(isOpen) {
    if (isOpen && !mayLook()) {
      // Ask again each time. Android answers by itself once it has been refused for good.
      sight = Sight.Unknown
      ask.launch(Manifest.permission.CAMERA)
    }
  }
  // It may have been allowed in Android's settings meanwhile.
  LifecycleResumeEffect(Unit) {
    if (mayLook()) sight = Sight.Allowed
    onPauseOrDispose {}
  }

  Box(
    Modifier
      .fillMaxSize()
      // When nothing should move, it doesn't grow: it fades in.
      .graphicsLayer { alpha = if (Motion.isStill) open().coerceIn(0f, 1f) else 1f }
      .drawWithContent {
        val centre = button()
        val start = 42.dp.toPx()
        val radius = mix(start, hypot(size.width, size.height), if (Motion.isStill) 1f else open().coerceIn(0f, 1f))
        val hole = Path().apply { addOval(Rect(centre, radius)) }
        clipPath(hole) { this@drawWithContent.drawContent() }
      }
      .background(Night)
      // Nothing behind this screen can be touched.
      .pointerInput(Unit) { awaitPointerEventScope { while (true) awaitPointerEvent().changes.forEach { it.consume() } } },
  ) {
    if (sight == Sight.Refused) {
      CannotSee(onOpenSettings, onClose)
      return@Box
    }
    val hasPicture = isOpen && sight == Sight.Allowed
    if (hasPicture) {
      var isDone by remember { mutableStateOf(false) }
      Camera(Modifier.fillMaxSize()) { text ->
        val code = pairingCode(text)
        if (code != null && !isDone) {
          isDone = true
          onCode(code)
        }
      }
    }
    Canvas(Modifier.fillMaxSize()) {
      val centre = Offset(size.width / 2, size.height * .385f)
      // Dims the camera's picture, most at the edges, so the words stay readable.
      val middle = if (hasPicture) Color(0x334A3F7C) else Color(0xFF4A3F7C)
      val edge = if (hasPicture) Night.copy(alpha = .78f) else Night
      drawRect(Brush.radialGradient(listOf(middle, edge), centre, size.height * .42f))
      for ((radius, alpha) in listOf(170f to .62f, 225f to .34f, 280f to .16f)) {
        drawCircle(Violet, radius.dp.toPx(), centre, alpha, Stroke(2.dp.toPx()))
      }
      val half = 115.dp.toPx()
      val bend = 22.dp.toPx()
      val arm = 34.dp.toPx()
      val corner = Path().apply {
        moveTo(centre.x - half, centre.y - half + arm)
        lineTo(centre.x - half, centre.y - half + bend)
        quadraticTo(centre.x - half, centre.y - half, centre.x - half + bend, centre.y - half)
        lineTo(centre.x - half + arm, centre.y - half)
      }
      for (turn in 0..3) rotate(turn * 90f, centre) {
        drawPath(corner, Color.White, style = Stroke(4.dp.toPx(), cap = StrokeCap.Round))
      }
    }
    AppName(Modifier.align(Alignment.TopCenter).statusBarsPadding().padding(top = 12.dp), Color.White)
    Under(.69f, SCAN_ROOM) {
      Heading(stringResource(R.string.point), colour = Color.White)
      Detail(stringResource(R.string.point_detail), Modifier.padding(top = 6.dp), Color.White)
    }
  }
}

@Composable
private fun CannotSee(onOpenSettings: () -> Unit, onClose: () -> Unit) {
  Canvas(Modifier.fillMaxSize()) {
    val centre = Offset(size.width / 2, size.height * .385f)
    val half = 115.dp.toPx()
    val bend = 22.dp.toPx()
    val arm = 34.dp.toPx()
    val corner = Path().apply {
      moveTo(centre.x - half, centre.y - half + arm)
      lineTo(centre.x - half, centre.y - half + bend)
      quadraticTo(centre.x - half, centre.y - half, centre.x - half + bend, centre.y - half)
      lineTo(centre.x - half + arm, centre.y - half)
    }
    for (turn in 0..3) rotate(turn * 90f, centre) {
      drawPath(corner, Color.White, .45f, Stroke(4.dp.toPx(), cap = StrokeCap.Round))
    }
  }
  AppName(Modifier.fillMaxWidth().wrapContentWidth().statusBarsPadding().padding(top = 12.dp), Color.White)
  Column(Modifier.fillMaxSize()) {
    Spacer(Modifier.fillMaxHeight(.385f))
    Icon(Icons.NoCamera, null, Modifier.align(Alignment.CenterHorizontally).offset(y = (-30).dp).size(60.dp), Color(0xFFB9A4FF))
  }
  // The round button under this closes the screen, so everything stays above it.
  Under(.56f, SCAN_ROOM) {
    Heading(stringResource(R.string.cannot_see), colour = Color.White)
    Detail(stringResource(R.string.cannot_see_detail), Modifier.padding(top = 6.dp, bottom = 28.dp), Color.White)
    PillButton(stringResource(R.string.open_settings), Modifier.fillMaxWidth(), onClick = onOpenSettings)
    PillButton(
      stringResource(R.string.look_nearby),
      Modifier.padding(top = 10.dp).fillMaxWidth(),
      Color.White.copy(alpha = .11f),
      onClick = onClose,
    )
  }
}
