package com.nascent.syncbridge.files

import android.text.format.Formatter
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.OpenMultipleDocuments
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.animateContentSize
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.home.OfferButtons
import com.nascent.syncbridge.home.sizeFrom
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Direction
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.link.Status
import com.nascent.syncbridge.ui.Detail
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.Heading
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.SoftButton
import com.nascent.syncbridge.ui.Way
import com.nascent.syncbridge.ui.atStart
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.mix
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.VioletDeep
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** How long a file that arrived stays in the slot. */
private const val ADMIRE = 4500L

/**
 * Things come down from the computer above the slanted edge, and go up to it from below. [open]
 * goes from 0 to 1 while the screen comes in, and [onReached] is called when a paper has flown
 * all the way up to the computer.
 */
@Composable
fun FilesScreen(bridge: Bridge, reach: Reach, bottomRoom: Dp, open: () -> Float, onReached: () -> Unit) {
  val look = LocalLook.current
  val scope = rememberCoroutineScope()
  val isAway = reach == Reach.Away

  val arriving = bridge.transfers.firstOrNull { it.direction == Direction.ToPhone }
  var admired by rememberSaveable { mutableStateOf<Long?>(null) }
  val isOver = arriving?.status is Status.Finished || arriving?.status is Status.Stopped
  LaunchedEffect(arriving?.id, isOver) {
    if (isOver) {
      delay(ADMIRE)
      admired = arriving.id
    }
  }
  val inSlot = arriving?.takeUnless { isOver && admired == it.id }
  val going = bridge.transfers.filter { it.direction == Direction.ToComputer }

  // The edge makes room for whatever is happening.
  val edge by animateFloatAsState(
    when {
      inSlot?.status == Status.Offered -> .62f
      isAway || going.isEmpty() -> .514f
      else -> .465f
    },
    Motion.travel,
    label = "edge",
  )
  val away by animateFloatAsState(if (isAway) 1f else 0f, Motion.fade, label = "away")

  val flight = remember { Animatable(1f) }
  val picker = rememberLauncherForActivityResult(OpenMultipleDocuments()) { files ->
    if (files.isNotEmpty()) {
      bridge.send(files)
      scope.launch {
        flight.snapTo(0f)
        flight.animateTo(1f, Motion.travel)
      }
      scope.launch {
        delay(330)
        onReached()
      }
    }
  }
  val pick = { picker.launch(arrayOf("*/*")) }

  BoxWithConstraints(Modifier.fillMaxSize()) {
    val height = maxHeight
    val slant = maxWidth * .17f
    Canvas(Modifier.fillMaxSize()) {
      val here = open().coerceIn(0f, 1f)
      drawRect(look.front, alpha = (here * 1.5f).coerceAtMost(1f))
      val left = size.height * mix(1.12f, edge, open())
      val right = left - slant.toPx()
      val stripe = 7.dp.toPx()
      val ground = Path().apply {
        moveTo(0f, left)
        lineTo(size.width, right)
        lineTo(size.width, size.height)
        lineTo(0f, size.height)
        close()
      }
      drawPath(ground, lerp(VioletDeep, look.grey, away))
      val band = Path().apply {
        moveTo(0f, left - 2 * stripe)
        lineTo(size.width, right - 2 * stripe)
        lineTo(size.width, right - stripe)
        lineTo(0f, left - stripe)
        close()
      }
      drawPath(band, look.stripe)
    }

    // Above: what the computer sends.
    Column(
      Modifier
        .fillMaxWidth()
        .fillMaxHeight(edge - .06f)
        .graphicsLayer {
          alpha = (open() * 2 - 1).coerceIn(0f, 1f)
          translationY = -60.dp.toPx() * (1 - open())
        }
        .statusBarsPadding()
        .padding(top = 62.dp)
        .verticalScroll(rememberScrollState())
        .padding(horizontal = 24.dp),
      Arrangement.Center,
      Alignment.CenterHorizontally,
    ) {
      Way(stringResource(R.string.from, bridge.computer.inWords()), isUp = false, look.softText, look.soft, Modifier.padding(bottom = 18.dp))
      Slot(
        drawing = inSlot?.let { drawingFor(it) },
        isOff = isAway,
        peek = when (val status = inSlot?.status) {
          null -> if (isAway) .1f else .22f
          is Status.Moving -> mix(.22f, 1f, if (inSlot.size > 0) status.bytes / inSlot.size.toFloat() else 1f)
          else -> 1f
        },
      )
      AnimatedContent(
        Triple(inSlot?.id, inSlot?.status?.let { it::class }, isAway),
        Modifier.padding(top = 20.dp),
        transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
        contentAlignment = Alignment.TopCenter,
        label = "slot",
      ) { (id, _, awayNow) ->
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
          val file = bridge.transfers.firstOrNull { it.id == id }
          when {
            file != null -> {
              Heading(file.name)
              val done = Modifier.padding(top = 4.dp)
              when (val status = file.status) {
                Status.Offered -> {
                  Detail(sizeFrom(file, bridge.computer), done)
                  OfferButtons(Modifier.padding(top = 18.dp), look.soft) { bridge.answerOffer(file.id, it) }
                }
                is Status.Moving -> Detail(progress(status.bytes, file.size), done)
                is Status.Stopped -> Detail(status.reason, done)
                Status.Waiting -> Detail(stringResource(R.string.file_next), done)
                Status.Finished -> Detail(stringResource(R.string.file_received, short(file.size)), done)
              }
            }
            awayNow -> {
              Heading(stringResource(R.string.its_away, bridge.computer.atStart()))
              Detail(stringResource(R.string.away_detail), Modifier.padding(top = 4.dp))
              SoftButton(stringResource(R.string.try_again), Modifier.padding(top = 16.dp), 48.dp, bridge::tryAgain)
            }
            else -> {
              Heading(stringResource(R.string.ready_to_receive))
              Detail(stringResource(R.string.ready_to_receive_detail, bridge.computer.inWords()), Modifier.padding(top = 4.dp))
            }
          }
        }
      }
    }

    // Below: what goes up.
    Box(
      Modifier
        .fillMaxSize()
        .padding(top = height * edge)
        .graphicsLayer { translationY = size.height * 1.1f * (1 - open()) }
        .navigationBarsPadding()
        .padding(bottom = bottomRoom),
    ) {
      val ink = if (isAway) look.greyText else Color.White
      Way(
        stringResource(R.string.send_to, bridge.computer.inWords()),
        isUp = true,
        ink,
        ink.copy(alpha = .14f),
        Modifier.align(Alignment.TopCenter).padding(top = 14.dp),
      )
      AnimatedContent(
        isAway || going.isEmpty(),
        Modifier.padding(top = 52.dp),
        transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
        label = "send",
      ) { isFan ->
        if (isFan) {
          Fan(isAway, isTight = inSlot?.status == Status.Offered, bridge.computer, pick)
        } else {
          Column(
            Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp).animateContentSize(),
            Arrangement.spacedBy(10.dp),
            Alignment.CenterHorizontally,
          ) {
            for (file in going) Item(file, bridge)
            ChooseFiles(Modifier.padding(vertical = 12.dp), pick)
          }
        }
      }
    }

    if (flight.value < 1f) {
      // Up to the pill, smaller and smaller.
      Paper(
        Drawings.Image,
        Modifier
          .offset(maxWidth / 2 - PAPER_WIDTH / 2, 0.dp)
          .graphicsLayer {
            val gone = flight.value.coerceIn(0f, 1f)
            val end = 62.dp.toPx()
            translationX = mix(0f, 42.dp.toPx() - maxWidth.toPx() / 2, gone * gone)
            translationY = mix(height.toPx() * .62f, end, gone) - size.height / 2
            scaleX = mix(1f, .12f, gone * gone)
            scaleY = scaleX
          },
      )
    }
  }
}

@Composable
internal fun short(bytes: Long): String = Formatter.formatShortFileSize(LocalContext.current, bytes)

@Composable
internal fun progress(bytes: Long, size: Long) = stringResource(R.string.file_moving, short(bytes), short(size))
