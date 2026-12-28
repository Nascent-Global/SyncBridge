package com.nascent.syncbridge

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.AnimationSpec
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.wrapContentSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.hideFromAccessibility
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.connect.CannotLook
import com.nascent.syncbridge.connect.Choose
import com.nascent.syncbridge.connect.Connected
import com.nascent.syncbridge.connect.Failed
import com.nascent.syncbridge.connect.Found
import com.nascent.syncbridge.connect.Left
import com.nascent.syncbridge.connect.Looking
import com.nascent.syncbridge.connect.MaterialComputer
import com.nascent.syncbridge.connect.MaterialScanButton
import com.nascent.syncbridge.connect.MayLook
import com.nascent.syncbridge.connect.NothingHere
import com.nascent.syncbridge.connect.SameNumber
import com.nascent.syncbridge.connect.ScanScreen
import com.nascent.syncbridge.connect.rememberRowsInSight
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Computer
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.ui.AppName
import com.nascent.syncbridge.ui.Handset
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.InPlainSight
import com.nascent.syncbridge.ui.LAPTOP_HEIGHT
import com.nascent.syncbridge.ui.LAPTOP_WIDTH
import com.nascent.syncbridge.ui.Laptop
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.RoundButton
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.mix
import com.nascent.syncbridge.ui.rememberInSight
import com.nascent.syncbridge.ui.theme.DarkLook
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.isMaterial
import kotlinx.coroutines.delay

/** Whether the app may use the local network. Android asks from version 17 on. */
enum class Access { Allowed, NotAsked, Refused }

internal enum class Scene {
  MayLook, CannotLook, Looking, Found, Choose, NothingHere, Failed, Left, SameNumber,

  /** There's a computer. Nothing is asked then, so this only shows while the screen makes way for what comes next. */
  Connected;

  val hasRings get() = this in setOf(MayLook, CannotLook, Looking, Found, Choose, Connected)
  val canScan get() = this in setOf(Looking, Found, Choose, NothingHere, Failed, Left)
}

/** What to show now. [hasCandidate] is whether there's one computer to offer, and [waitedLong] whether it's time to help. */
internal fun scene(bridge: Bridge, access: Access, hasCandidate: Boolean, waitedLong: Boolean) = when {
  bridge.computer != null -> Scene.Connected
  access == Access.NotAsked -> Scene.MayLook
  access == Access.Refused -> Scene.CannotLook
  // It stays until the computer's person has answered, or someone here says no.
  bridge.number != null -> Scene.SameNumber
  bridge.leftBy != null -> Scene.Left
  bridge.problem != null -> Scene.Failed
  bridge.nearby.size > 1 -> Scene.Choose
  hasCandidate -> Scene.Found
  waitedLong -> Scene.NothingHere
  else -> Scene.Looking
}

/** Where the computer is, as shares of the screen, and how wide it is. */
private fun Scene.place() = when (this) {
  Scene.NothingHere, Scene.Failed, Scene.Left -> Triple(.5f, .215f, 180)
  Scene.Choose -> Triple(.5f, .185f, 104)
  Scene.SameNumber -> Triple(.5f, .247f, 220)
  Scene.Connected -> Triple(.41f, .275f, 232)
  else -> Triple(.5f, .364f, 270)
}

private const val PATIENCE = 9000L

/** How long a tapped computer may take to show its number. */
private const val ASKING = 8000L

/**
 * Everything before there's a computer is one stage. The computer is drawn once and travels from
 * place to place, while the words around it fade. That's what makes it feel like one thing.
 */
@Composable
fun Stage(
  bridge: Bridge,
  access: Access,
  onAskAccess: () -> Unit,
  onOpenSettings: () -> Unit,
  onDark: (Boolean) -> Unit,
) {
  val look = LocalLook.current
  val view = LocalView.current

  var isScanning by rememberSaveable { mutableStateOf(false) }
  // The computer that was tapped, until it answers. Only one is asked at a time.
  var asked by rememberSaveable { mutableStateOf<String?>(null) }
  val ask = { to: Computer ->
    if (asked == null) {
      asked = to.id
      bridge.connect(to)
    }
  }

  val computer = bridge.computer
  val nearby = bridge.nearby
  // One computer nearby gets the whole screen. Several are listed.
  val candidate = nearby.singleOrNull() ?: nearby.firstOrNull { it.id == asked }

  val waitedLong by produceState(false, nearby.isEmpty(), computer == null, access) {
    value = false
    if (nearby.isEmpty() && computer == null && access == Access.Allowed) {
      delay(PATIENCE)
      value = true
    }
  }

  val scene = scene(bridge, access, candidate != null, waitedLong)

  // "Asking it to connect" ends when the number was turned down, or when nothing came of it.
  LaunchedEffect(asked, bridge.number) {
    if (asked == null || bridge.number != null) return@LaunchedEffect
    delay(ASKING)
    asked = null
  }
  LaunchedEffect(bridge.problem) {
    if (bridge.problem != null) {
      asked = null
      Touch.Failed.play(view)
    }
  }
  // Neither a computer nor a number may stay hidden behind the camera.
  LaunchedEffect(computer == null, bridge.number == null) { if (computer != null || bridge.number != null) isScanning = false }
  LaunchedEffect(bridge) {
    // You feel it when something changes, not when it was already so.
    var isFirst = true
    var before: String? = null
    snapshotFlow { bridge.computer?.id }.collect { now ->
      if (!isFirst && before == null && now != null) Touch.Connected.play(view)
      before = now
      isFirst = false
    }
  }

  BackHandler(isScanning || scene == Scene.SameNumber) {
    if (isScanning) {
      isScanning = false
    } else {
      asked = null
      bridge.number?.let { bridge.refuseNumber(it.number) }
    }
  }
  LaunchedEffect(isScanning, look.isDark) { onDark(isScanning || look.isDark) }

  // In Material the page has its own colour, and the computer is drawn in one of Material's shapes.
  val material = isMaterial
  BoxWithConstraints(Modifier.fillMaxSize().background(if (material) look.front else look.back)) {
    val density = LocalDensity.current
    val width = constraints.maxWidth.toFloat()
    val height = constraints.maxHeight.toFloat()
    val bottom = WindowInsets.navigationBars.getBottom(density).toFloat()
    fun px(dp: Number) = dp.toFloat() * density.density

    // Everything that moves. The values are only read while drawing.
    val place = scene.place()
    // Low screens get a smaller computer.
    val fit = minOf(1f, height / px(LAPTOP_HEIGHT) * .3f / (300 / LAPTOP_WIDTH), width / px(LAPTOP_WIDTH))
    val laptopX = glide(width * place.first)
    val laptopY = glide(height * place.second)
    val laptopWidth = glide(px(place.third) * fit)
    // When nothing should move, it doesn't travel: it fades in at its new place.
    val arrived = remember(place) { Animatable(if (Motion.isStill) 0f else 1f) }
    LaunchedEffect(arrived) { arrived.animateTo(1f, Motion.fade) }

    val isHere = computer != null && bridge.reach == Reach.Here
    val found = glide(if (computer != null || scene == Scene.Found || scene == Scene.SameNumber) 1f else 0f, Motion.fade)
    val near = glide(if (computer != null && bridge.reach != Reach.Here) 0f else 1f, Motion.light)
    val lit = glide(if (isHere) 1f else 0f, Motion.connect)
    val dots = glide(if (scene == Scene.SameNumber) 1f else 0f, Motion.fade)
    val glow = glide(if (scene == Scene.SameNumber) 1f else 0f, Motion.pop)
    val rings = glide(if (scene.hasRings) 1f else 0f, if (scene.hasRings) Motion.fade else Motion.connect)
    // Where the rings fade out: above the list when there's one, else under the computer.
    val ringsEnd = glide(height * if (scene == Scene.Choose) .3f else .55f)
    val together = glide(if (scene == Scene.Connected) 1f else 0f, if (Motion.isStill) Motion.fade else Motion.pop)
    val scan = glide(if (isScanning) 1f else 0f, Motion.connect)

    if (material) MaterialComputer(scene, isHere, maxHeight, bridge.number?.number)
    if (!material && rings.isSeen()) Rings({ Offset(laptopX.value, laptopY.value) }, { rings.value }) { ringsEnd.value }
    if (!material) Canvas(Modifier.fillMaxSize()) {
      val size = 165.dp.toPx() * laptopWidth.value / (300.dp.toPx() * fit)
      if (glow.value > .001f) drawCircle(look.glow, size * glow.value, Offset(laptopX.value, laptopY.value), glow.value.coerceIn(0f, 1f))
    }

    if (!material) Laptop(
      Modifier
        .clearAndSetSemantics { hideFromAccessibility() }
        .requiredLaptop()
        .graphicsLayer {
          val scale = laptopWidth.value / size.width
          transformOrigin = TransformOrigin(0f, 0f)
          scaleX = scale
          scaleY = scale
          translationX = laptopX.value - size.width * scale / 2
          translationY = laptopY.value - size.height * scale / 2
          alpha = arrived.value.coerceIn(0f, 1f)
        },
      { found.value },
      { lit.value },
      { near.value },
      { dots.value },
    )
    if (!material && together.isSeen()) {
      Handset(
        156.dp,
        Modifier.graphicsLayer {
          translationX = laptopX.value + laptopWidth.value * .37f + Motion.aside(40.dp.toPx() * (1 - together.value))
          translationY = laptopY.value - size.height * .48f
          alpha = together.value.coerceIn(0f, 1f)
        },
      )
    }

    AnimatedContent(
      scene,
      transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
      label = "words",
    ) { now ->
      // While it fades out, what it was about may be gone already.
      Box(Modifier.fillMaxSize()) {
        AppName(Modifier.align(Alignment.TopCenter).statusBarsPadding().padding(top = 12.dp))
        when (now) {
          Scene.MayLook -> MayLook(onAskAccess)
          Scene.CannotLook -> CannotLook(onOpenSettings)
          Scene.Looking -> Looking()
          Scene.Found -> {
            // The tap on "Connect" is this phone's whole yes, so no other app may draw over it.
            InPlainSight()
            var last by remember { mutableStateOf(candidate) }
            if (candidate != null) last = candidate
            last?.let {
              // It comes up by itself when anything on the network calls itself a computer. A finger
              // that was on its way to something else isn't a yes, so a tap this soon doesn't count.
              val isInSight = rememberInSight(it.id)
              Found(it, isAsked = asked != null) { if (isInSight()) ask(it) }
            }
          }
          Scene.Choose -> {
            // The same goes for a tap on one of several, row by row.
            InPlainSight()
            val isInSight = rememberRowsInSight(nearby)
            Choose(nearby, asked) { if (isInSight(it)) ask(it) }
          }
          Scene.NothingHere -> NothingHere()
          Scene.Failed -> {
            var problem by remember { mutableStateOf(bridge.problem) }
            bridge.problem?.let { problem = it }
            var name by remember { mutableStateOf(bridge.problemWith) }
            if (bridge.problem != null) name = bridge.problemWith
            problem?.let { Failed(it, name, bridge::forgetProblem) }
          }
          Scene.Left -> {
            var name by remember { mutableStateOf("") }
            bridge.leftBy?.let { name = it }
            Left(name, bridge::forgetProblem)
          }
          Scene.SameNumber -> {
            var last by remember { mutableStateOf(bridge.number) }
            bridge.number?.let { last = it }
            last?.let { shown ->
              SameNumber(shown) {
                asked = null
                // For the number that this button was drawn with, whatever has come since.
                bridge.refuseNumber(shown.number)
              }
            }
          }
          Scene.Connected -> Connected(computer, bridge.reach)
        }
      }
    }

    // The scan button grows into the camera, and closes it again.
    val button = Offset(width / 2, height - bottom - px(86))
    if (scan.isSeen()) {
      ScanScreen(
        isScanning,
        { scan.value },
        { button },
        onCode = { code ->
          isScanning = false
          Touch.PastThePoint.play(view)
          bridge.useCode(code)
        },
        onOpenSettings,
        onClose = { isScanning = false },
      )
    }
    val canScan = scene.canScan || isScanning
    val scanButton = glide(if (canScan) 1f else 0f, Motion.fade)
    if (scanButton.isSeen()) {
      ScanButton(
        isScanning,
        { scanButton.value },
        { scan.value },
        Modifier.offset(maxWidth / 2 - 49.dp, with(density) { (button.y - px(49)).toDp() }),
      ) { if (canScan) isScanning = !isScanning }
    }
  }
}

@Composable
private fun glide(target: Float, how: AnimationSpec<Float> = Motion.travel): State<Float> =
  animateFloatAsState(target, how, visibilityThreshold = .0005f, label = "glide")

/** Changes only when something appears or disappears, not on every step of the way. */
@Composable
private fun State<Float>.isSeen(): Boolean {
  val isSeen by remember(this) { derivedStateOf { value > .002f } }
  return isSeen
}

@Composable
private fun ScanButton(
  isScanning: Boolean,
  shown: () -> Float,
  open: () -> Float,
  modifier: Modifier,
  onClick: () -> Unit,
) {
  val look = LocalLook.current
  if (isMaterial) return MaterialScanButton(isScanning, shown, open, modifier, onClick)
  Box(
    modifier
      .size(98.dp)
      .graphicsLayer {
        alpha = shown().coerceIn(0f, 1f)
        translationY = Motion.aside(40.dp.toPx() * (1 - shown()))
      }
      .drawBehind {
        // Open, it lies on the scanning screen, which is always dark.
        val share = open().coerceIn(0f, 1f)
        drawCircle(lerp(look.halo, DarkLook.halo, share))
        drawCircle(lerp(look.fill, DarkLook.raised, share), 42.dp.toPx())
      },
    Alignment.Center,
  ) {
    RoundButton(
      if (isScanning) Icons.Close else Icons.Scan,
      stringResource(if (isScanning) R.string.close else R.string.scan),
      84.dp,
      Color.Transparent,
      look.onFill,
      onClick = onClick,
    )
  }
}

/** Keeps the drawing at its own size, whatever room there is. */
private fun Modifier.requiredLaptop() =
  wrapContentSize(Alignment.TopStart, unbounded = true).size(LAPTOP_WIDTH.dp, LAPTOP_HEIGHT.dp)

/**
 * The signal. It spreads while looking for a computer, and closes in on it when [share] goes to 0.
 * Nothing passes below [end]. When nothing should move, they stand still around the computer.
 */
@Composable
internal fun Rings(centre: () -> Offset, share: () -> Float, end: () -> Float) {
  val look = LocalLook.current
  val isStill = Motion.isStill
  val time = if (isStill) {
    remember { mutableFloatStateOf(.12f) }
  } else {
    rememberInfiniteTransition(label = "rings").animateFloat(0f, 1f, infiniteRepeatable(tween(3400, easing = LinearEasing)), label = "time")
  }
  Canvas(Modifier.fillMaxSize()) {
    val pen = Stroke(2.dp.toPx())
    val strength = share().coerceIn(0f, 1f)
    for (i in 0..3) {
      val along = (time.value + i / 4f) % 1f
      val radius = mix(96f, 130f + along * 230f, if (isStill) 1f else strength)
      val alpha = minOf(1f, along * 6) * (1 - along) * .75f * strength
      drawCircle(look.accent, radius.dp.toPx(), centre(), alpha, pen)
    }
    val from = end()
    if (from >= size.height) return@Canvas
    val fade = Brush.verticalGradient(listOf(look.back.copy(alpha = 0f), look.back), from, from + 34.dp.toPx())
    drawRect(fade, Offset(0f, from), Size(size.width, size.height - from))
  }
}
