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
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.indication
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentSize
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.hideFromAccessibility
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.clipboard.ClipboardScreen
import com.nascent.syncbridge.connect.ByItself
import com.nascent.syncbridge.connect.CannotLook
import com.nascent.syncbridge.connect.Choose
import com.nascent.syncbridge.connect.Failed
import com.nascent.syncbridge.connect.Found
import com.nascent.syncbridge.connect.Looking
import com.nascent.syncbridge.connect.MayLook
import com.nascent.syncbridge.connect.NothingHere
import com.nascent.syncbridge.connect.SameNumber
import com.nascent.syncbridge.connect.ScanScreen
import com.nascent.syncbridge.files.FilesScreen
import com.nascent.syncbridge.files.drawingFor
import com.nascent.syncbridge.home.HomeOffer
import com.nascent.syncbridge.home.HomeWords
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.link.Status
import com.nascent.syncbridge.settings.DisconnectQuestion
import com.nascent.syncbridge.settings.SettingsScreen
import com.nascent.syncbridge.ui.AppName
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.LAPTOP_HEIGHT
import com.nascent.syncbridge.ui.LAPTOP_WIDTH
import com.nascent.syncbridge.ui.Laptop
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.RoundButton
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.mix
import com.nascent.syncbridge.ui.press
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.Night
import com.nascent.syncbridge.ui.theme.VioletDeep
import com.nascent.syncbridge.ui.theme.VioletPale
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** Whether the app may use the local network. Android asks from version 17 on. */
enum class Access { Allowed, NotAsked, Refused }

private enum class Scene {
  MayLook, CannotLook, Looking, Found, Choose, NothingHere, Failed, SameNumber, ByItself, Home, Offer, Settings, Feature;

  val hasRings get() = this in setOf(MayLook, CannotLook, Looking, Found, Choose, ByItself)
  val canScan get() = this in setOf(Looking, Found, Choose, NothingHere, Failed)
  val hasAppName get() = this < Home
  val hasName get() = this in setOf(Found, Home, Settings, Feature)
}

/** Where the computer is, as shares of the screen, and how wide it is. */
private fun Scene.place() = when (this) {
  Scene.NothingHere, Scene.Failed -> Triple(.5f, .215f, 180)
  Scene.Choose -> Triple(.5f, .185f, 104)
  Scene.SameNumber -> Triple(.5f, .247f, 220)
  Scene.ByItself -> Triple(.41f, .275f, 232)
  Scene.Home -> Triple(.5f, .29f, 260)
  Scene.Offer -> Triple(.5f, .245f, 300)
  Scene.Settings -> Triple(.5f, .165f, 170)
  else -> Triple(.5f, .364f, 270)
}

/** Shorter interruptions than this aren't worth mentioning. */
private const val BLINK = 2000L
private const val PATIENCE = 9000L

/** How long after sharing a file the app still opens Files for it, in nanoseconds. */
private const val SHARE_IS_FRESH = 5_000_000_000L

/** How long a tapped computer may take to show its number. */
private const val ASKING = 8000L

/**
 * The whole app is one stage. The computer, its name and the features are drawn once and travel
 * from place to place, while the words around them fade. That's what makes it feel like one thing.
 */
@Composable
fun Stage(
  bridge: Bridge,
  access: Access,
  /** When something was last shared into the app from another one, or 0, and what shows it. */
  sharedAt: Long,
  sharedTo: Feature,
  /** Closes the app, back to where the sharing started. */
  onLeave: () -> Unit,
  onAskAccess: () -> Unit,
  onOpenSettings: () -> Unit,
  onDark: (Boolean) -> Unit,
) {
  val look = LocalLook.current
  val view = LocalView.current
  val scope = rememberCoroutineScope()

  var feature by rememberSaveable { mutableStateOf<Feature?>(null) }
  var inSettings by rememberSaveable { mutableStateOf(false) }
  var isLeaving by rememberSaveable { mutableStateOf(false) }
  var isScanning by rememberSaveable { mutableStateOf(false) }
  var chosen by rememberSaveable { mutableStateOf<String?>(null) }
  // Whether Files was opened by sharing from another app. Then going back leads there again.
  var fromShare by rememberSaveable { mutableStateOf(false) }
  var seenShare by rememberSaveable { mutableLongStateOf(0) }

  val computer = bridge.computer
  val nearby = bridge.nearby
  // One computer nearby gets the whole screen. Several are listed, and `chosen` is the one
  // that was tapped.
  val candidate = nearby.singleOrNull() ?: nearby.firstOrNull { it.id == chosen }

  val waitedLong by produceState(false, nearby.isEmpty(), computer == null, access) {
    value = false
    if (nearby.isEmpty() && computer == null && access == Access.Allowed) {
      delay(PATIENCE)
      value = true
    }
  }
  val reach by produceState(bridge.reach, bridge.reach) {
    if (bridge.reach == Reach.Reconnecting) delay(BLINK)
    value = bridge.reach
  }
  val offer = bridge.transfers.firstOrNull { it.status == Status.Offered }

  val scene = when {
    computer != null && bridge.connectsByItself == null -> Scene.ByItself
    computer != null && feature != null -> Scene.Feature
    computer != null && inSettings -> Scene.Settings
    computer != null && offer != null -> Scene.Offer
    computer != null -> Scene.Home
    access == Access.NotAsked -> Scene.MayLook
    access == Access.Refused -> Scene.CannotLook
    bridge.number != null -> Scene.SameNumber
    bridge.problem != null -> Scene.Failed
    nearby.size > 1 -> Scene.Choose
    candidate != null -> Scene.Found
    waitedLong -> Scene.NothingHere
    else -> Scene.Looking
  }

  // "Asking it to connect" ends when the number was turned down, or when nothing came of it.
  LaunchedEffect(chosen, bridge.number) {
    if (chosen == null || bridge.number != null) return@LaunchedEffect
    delay(ASKING)
    chosen = null
  }
  LaunchedEffect(bridge.problem) {
    if (bridge.problem != null) {
      chosen = null
      Touch.Failed.play(view)
    }
  }
  // What's shared skips Home: it shows up in Files, on its way.
  LaunchedEffect(sharedAt, computer != null, bridge.connectsByItself != null) {
    if (sharedAt == seenShare || computer == null || bridge.connectsByItself == null) return@LaunchedEffect
    seenShare = sharedAt
    // Unless a computer only got connected long after. Those files weren't kept.
    if (System.nanoTime() - sharedAt > SHARE_IS_FRESH) return@LaunchedEffect
    inSettings = false
    isLeaving = false
    feature = sharedTo
    fromShare = true
  }
  LaunchedEffect(feature == null) { if (feature == null) fromShare = false }
  LaunchedEffect(computer == null) {
    if (computer == null) {
      feature = null
      inSettings = false
      isLeaving = false
    } else {
      isScanning = false
    }
  }
  LaunchedEffect(bridge) {
    // You feel it when something changes, not when it was already so.
    var before: Pair<String?, Map<Long, Status>>? = null
    snapshotFlow { bridge.computer?.id to bridge.transfers.associate { it.id to it.status } }.collect { now ->
      val was = before
      before = now
      if (was == null) return@collect
      if (was.first == null && now.first != null) Touch.Connected.play(view)
      val changed = now.second.filter { (id, status) -> was.second[id] != status }.values
      if (changed.any { it is Status.Stopped }) Touch.Failed.play(view)
      else if (changed.any { it is Status.Finished }) Touch.Landed.play(view)
    }
  }

  BackHandler(scene == Scene.Settings || scene == Scene.Feature || isLeaving || isScanning || scene == Scene.SameNumber) {
    when {
      isScanning -> isScanning = false
      isLeaving -> isLeaving = false
      scene == Scene.SameNumber -> {
        chosen = null
        bridge.answerNumber(false)
      }
      feature != null -> if (fromShare) onLeave() else feature = null
      else -> inSettings = false
    }
  }
  LaunchedEffect(isScanning, look.isDark) { onDark(isScanning || look.isDark) }

  BoxWithConstraints(Modifier.fillMaxSize().background(look.back)) {
    val density = LocalDensity.current
    val width = constraints.maxWidth.toFloat()
    val height = constraints.maxHeight.toFloat()
    val top = WindowInsets.statusBars.getTop(density).toFloat()
    val bottom = WindowInsets.navigationBars.getBottom(density).toFloat()
    fun px(dp: Number) = dp.toFloat() * density.density

    var nameSize by remember { mutableStateOf(IntSize.Zero) }
    val nameHeight: Dp = with(density) { nameSize.height.toDp() }

    // Everything that moves. The values are only read while drawing.
    val inFeature = scene == Scene.Feature
    val pillMiddle = top + px(30)
    val place = scene.place()
    // Low screens get a smaller computer.
    val fit = minOf(1f, height / px(LAPTOP_HEIGHT) * .3f / (300 / LAPTOP_WIDTH), width / px(LAPTOP_WIDTH))
    // In the pill, it sits behind the arrow that leads back.
    val laptopX = glide(if (inFeature) px(66) else width * place.first)
    val laptopY = glide(if (inFeature) pillMiddle else height * place.second)
    val laptopWidth = glide(if (inFeature) px(28) else px(place.third) * fit)

    val nameScaleTarget = when {
      inFeature -> 15f / 32
      scene == Scene.Settings -> .84f
      else -> 1f
    }
    val nameY = glide(
      when (scene) {
        Scene.Feature -> pillMiddle - nameSize.height / 2f
        Scene.Settings -> height * .375f * .67f
        Scene.Home -> height * .455f
        else -> height * .575f
      },
    )
    val nameScale = glide(nameScaleTarget)
    val nameAlpha = glide(if (scene.hasName) 1f else 0f, Motion.fade)

    val isHere = computer != null && reach == Reach.Here
    val open = glide(if (inFeature) 1f else 0f)
    val found = glide(if (computer != null || scene == Scene.Found || scene == Scene.SameNumber) 1f else 0f, Motion.fade)
    val near = glide(if (computer != null && reach != Reach.Here) 0f else 1f, Motion.fade)
    val lit = glide(if (isHere) 1f else 0f, Motion.connect)
    val dots = glide(if (scene == Scene.SameNumber) 1f else 0f, Motion.fade)
    val glow = glide(if (scene == Scene.SameNumber || isHere && scene in setOf(Scene.Home, Scene.Offer)) 1f else 0f, Motion.pop)
    val rings = glide(if (scene.hasRings) 1f else 0f, if (scene.hasRings) Motion.fade else Motion.connect)
    val isWaiting = scene == Scene.Home && reach == Reach.Reconnecting
    val ring = glide(if (isWaiting) 1f else 0f, Motion.fade)
    // Where the rings fade out: above the list when there's one, else under the computer.
    val ringsEnd = glide(height * if (scene == Scene.Choose) .3f else .55f)
    val isTogether = scene == Scene.ByItself
    val together = glide(if (isTogether) 1f else 0f, Motion.pop)
    val mine = glide(if (scene == Scene.Home) 1f else 0f, Motion.pop)
    val offered = glide(if (scene == Scene.Offer) 1f else 0f, Motion.pop)
    val scan = glide(if (isScanning) 1f else 0f, Motion.connect)

    if (rings.isSeen() || ring.isSeen()) {
      Rings({ Offset(laptopX.value, laptopY.value) }, { rings.value }, { ring.value }) { ringsEnd.value }
    }
    Canvas(Modifier.fillMaxSize()) {
      val centre = Offset(laptopX.value, laptopY.value)
      val size = 165.dp.toPx() * laptopWidth.value / (300.dp.toPx() * fit)
      val here = glow.value * (1 - open.value).coerceIn(0f, 1f)
      if (here > .001f) drawCircle(look.glow, size * glow.value, centre, here.coerceIn(0f, 1f))
    }

    // A file that's offered comes out from under the computer.
    if (offered.isSeen()) {
      val drawing = remember(offer?.id) { offer?.let(::drawingFor) ?: drawingFor("") }
      Box(
        Modifier
          .size(128.dp, 148.dp)
          .graphicsLayer {
            val laptopHeight = laptopWidth.value * LAPTOP_HEIGHT / LAPTOP_WIDTH
            translationX = laptopX.value - size.width / 2
            translationY = laptopY.value + laptopHeight / 2 - size.height * (1 - offered.value) - 10.dp.toPx()
            alpha = (offered.value * 2).coerceIn(0f, 1f)
          }
          .background(if (look.isDark) VioletPale else Color.White, RoundedCornerShape(bottomStart = 20.dp, bottomEnd = 20.dp)),
        Alignment.Center,
      ) {
        Icon(drawing, null, Modifier.size(58.dp), VioletDeep)
      }
    }

    // Files stays until it has slid away completely.
    var shown by remember { mutableStateOf(feature) }
    if (feature != null) shown = feature
    val isOpen = open.isSeen()
    var hit by remember { mutableFloatStateOf(0f) }
    if (isOpen && computer != null) {
      when (shown) {
        Feature.Files -> FilesScreen(
          bridge,
          reach,
          if (Feature.ready.size > 1) 96.dp else 12.dp,
          { open.value },
          onReached = { hit += 1 },
        )
        Feature.Clipboard -> ClipboardScreen(bridge, reach, 96.dp) { open.value }
        else -> Unit
      }
    }

    // The pill that the computer settles into. It brings you back to Home.
    val pulse = remember { Animatable(0f) }
    LaunchedEffect(hit) {
      if (hit > 0) {
        pulse.snapTo(1f)
        pulse.animateTo(0f, Motion.pop)
      }
    }
    if (isOpen) {
      val home = stringResource(R.string.to_home, computer?.name.orEmpty())
      Box(
        Modifier
          .offset(16.dp, with(density) { (pillMiddle - px(22)).toDp() })
          .size(86.dp + with(density) { (nameSize.width * 15f / 32).toDp() }, 44.dp)
          .graphicsLayer {
            alpha = open.value.coerceIn(0f, 1f)
            scaleX = 1 + pulse.value * .12f
            scaleY = scaleX
          }
          .press(CircleShape, look.pill) { feature = null }
          .drawBehind { drawRect(look.ring, alpha = pulse.value.coerceIn(0f, 1f) * .4f) }
          .semantics { contentDescription = home },
        Alignment.CenterStart,
      ) {
        // Tells newcomers that this is the way back.
        Icon(Icons.Back, null, Modifier.padding(start = 10.dp).size(20.dp), look.text)
      }
    }

    Laptop(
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
        },
      { found.value },
      { lit.value },
      { near.value },
      { dots.value },
    )
    if (together.isSeen()) {
      Box(
        Modifier.size(76.dp, 156.dp).graphicsLayer {
          translationX = laptopX.value + laptopWidth.value * .37f + 40.dp.toPx() * (1 - together.value)
          translationY = laptopY.value - size.height * .48f
          alpha = together.value.coerceIn(0f, 1f)
        }.background(look.body, RoundedCornerShape(15.dp)).padding(5.dp).background(VioletDeep, RoundedCornerShape(10.dp)),
      )
    }

    // On Home, this phone stands in front of its computer, and dots travel between the two
    // for as long as they're connected.
    if (mine.isSeen()) {
      if (isHere) LinkDots({ Offset(laptopX.value, laptopY.value) }, { laptopWidth.value }, { mine.value * (1 - open.value * 4) })
      Box(
        Modifier.size(58.dp, 119.dp).graphicsLayer {
          val scale = laptopWidth.value / 260.dp.toPx()
          transformOrigin = TransformOrigin(0f, 0f)
          scaleX = scale
          scaleY = scale
          translationX = laptopX.value + laptopWidth.value * .29f
          translationY = laptopY.value + laptopWidth.value * .077f + 24.dp.toPx() * (1 - mine.value)
          alpha = (mine.value * (1 - open.value * 4)).coerceIn(0f, 1f)
        }.background(look.body, RoundedCornerShape(13.dp)).padding(4.dp).background(VioletDeep, RoundedCornerShape(9.dp)),
      )
    }

    val shownName = when {
      computer == null -> candidate?.name
      scene == Scene.Home && reach == Reach.Away -> stringResource(R.string.is_away, computer.name)
      else -> computer.name
    }
    // Remembered, so that it can fade out after the computer has gone.
    var lastName by remember { mutableStateOf("") }
    if (shownName != null) lastName = shownName
    Text(
      lastName,
      Modifier
        .graphicsLayer {
          transformOrigin = TransformOrigin(0f, .5f)
          scaleX = nameScale.value
          scaleY = nameScale.value
          // In the middle, or next to the small computer in the pill.
          translationX = mix((width - size.width * nameScale.value) / 2, px(86), open.value)
          translationY = nameY.value
          alpha = nameAlpha.value.coerceIn(0f, 1f)
        }
        .widthIn(max = maxWidth - 48.dp)
        .onSizeChanged { nameSize = it }
        .then(if (scene.hasName && !inFeature) Modifier else Modifier.clearAndSetSemantics { hideFromAccessibility() }),
      color = look.text,
      maxLines = 1,
      overflow = TextOverflow.Ellipsis,
      style = MaterialTheme.typography.headlineLarge,
    )

    AnimatedContent(
      scene,
      transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
      label = "words",
    ) { now ->
      // While it fades out, what it was about may be gone already.
      val about = computer ?: candidate
      Box(Modifier.fillMaxSize()) {
        if (now.hasAppName) AppName(Modifier.align(Alignment.TopCenter).statusBarsPadding().padding(top = 12.dp))
        when (now) {
          Scene.MayLook -> MayLook(onAskAccess)
          Scene.CannotLook -> CannotLook(onOpenSettings)
          Scene.Looking -> Looking()
          Scene.Found -> Found(nameHeight) { candidate?.let(bridge::connect) }
          Scene.Choose -> Choose(nearby, chosen) {
            chosen = it.id
            bridge.connect(it)
          }
          Scene.NothingHere -> NothingHere()
          Scene.Failed -> {
            var problem by remember { mutableStateOf(bridge.problem) }
            bridge.problem?.let { problem = it }
            problem?.let { Failed(it, about, bridge::forgetProblem) }
          }
          Scene.SameNumber -> {
            var number by remember { mutableStateOf("") }
            bridge.number?.let { number = it }
            SameNumber(number, about) { matches ->
              if (!matches) chosen = null
              bridge.answerNumber(matches)
            }
          }
          Scene.ByItself -> ByItself(about, bridge::setConnectsByItself)
          Scene.Home -> HomeWords(bridge, reach, nameHeight, { isLeaving = true }) { feature = Feature.Files }
          Scene.Offer -> {
            var last by remember { mutableStateOf(offer) }
            if (offer != null) last = offer
            last?.let { file -> HomeOffer(file, about) { bridge.answerOffer(file.id, it) } }
          }
          Scene.Settings -> SettingsScreen(bridge, reach, nameHeight) { isLeaving = true }
          Scene.Feature -> Unit
        }
      }
    }

    if (scene == Scene.Home) {
      val label = stringResource(R.string.to_settings, computer?.name.orEmpty())
      Box(
        Modifier
          .offset(maxWidth / 2 - 130.dp, maxHeight * .29f - 82.dp)
          .size(260.dp, 164.dp)
          .clickable(null, null, role = Role.Button) { inSettings = true }
          .semantics { contentDescription = label },
      )
    }
    if (scene == Scene.Home) {
      RoundButton(
        Icons.Settings,
        stringResource(R.string.to_settings, computer?.name.orEmpty()),
        48.dp,
        look.circle,
        look.text,
        Modifier.align(Alignment.TopEnd).statusBarsPadding().padding(16.dp, 8.dp),
      ) { inSettings = true }
    }
    if (scene == Scene.Settings) {
      RoundButton(
        Icons.Back,
        stringResource(R.string.back),
        48.dp,
        look.circle,
        look.text,
        Modifier.statusBarsPadding().padding(16.dp, 8.dp),
      ) { inSettings = false }
    }

    Features(
      isShown = scene in setOf(Scene.Home, Scene.Offer, Scene.Feature),
      isOff = reach == Reach.Away,
      feature,
      { open.value },
      width,
      height - bottom,
    ) { feature = it }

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

    AnimatedContent(
      isLeaving,
      transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
      label = "leaving",
    ) { asks ->
      Box(Modifier.fillMaxSize()) {
        if (asks) {
          Box(Modifier.fillMaxSize().background(Night.copy(alpha = .45f)).clickable(null, null) { isLeaving = false })
          Box(
            Modifier.align(Alignment.BottomCenter).animateEnterExit(slideInVertically { it / 3 }, slideOutVertically { it / 3 }),
          ) {
            DisconnectQuestion(bridge) { yes ->
              isLeaving = false
              if (yes) bridge.disconnect()
            }
          }
        }
      }
    }
  }
}

@Composable
private fun glide(target: Float, how: AnimationSpec<Float> = Motion.travel): State<Float> =
  animateFloatAsState(target, how, visibilityThreshold = .0005f, label = "glide")

/** Dots that travel from the computer at [centre] to the phone in front of it. */
@Composable
private fun LinkDots(centre: () -> Offset, width: () -> Float, shown: () -> Float) {
  val look = LocalLook.current
  val time by rememberInfiniteTransition(label = "link")
    .animateFloat(0f, 1f, infiniteRepeatable(tween(1800, easing = LinearEasing)), label = "time")
  Canvas(Modifier.fillMaxSize()) {
    val strength = shown().coerceIn(0f, 1f)
    if (strength <= 0f) return@Canvas
    val from = centre() + Offset(width() * .16f, width() * .41f)
    val to = centre() + Offset(width() * .30f, width() * .28f)
    for (i in 0..3) {
      val along = (time + i / 4f) % 1f
      // They grow as they get closer, and fade in and out at the ends.
      val fade = minOf(1f, along * 4, (1 - along) * 4)
      drawCircle(look.accent, mix(2f, 4f, along).dp.toPx(), from + (to - from) * along, fade * strength)
    }
  }
}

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
  Box(
    modifier
      .size(98.dp)
      .graphicsLayer {
        alpha = shown().coerceIn(0f, 1f)
        translationY = 40.dp.toPx() * (1 - shown())
      }
      .drawBehind {
        val strength = if (look.isDark) .14f else mix(.55f, .1f, open().coerceIn(0f, 1f))
        drawCircle(Color.White, alpha = strength)
        drawCircle(lerp(VioletDeep, Color(0xFF4F4870), open().coerceIn(0f, 1f)), 42.dp.toPx())
      },
    Alignment.Center,
  ) {
    RoundButton(
      if (isScanning) Icons.Close else Icons.Scan,
      stringResource(if (isScanning) R.string.close else R.string.scan),
      84.dp,
      Color.Transparent,
      Color.White,
      onClick = onClick,
    )
  }
}

/** Keeps the drawing at its own size, whatever room there is. */
private fun Modifier.requiredLaptop() =
  wrapContentSize(Alignment.TopStart, unbounded = true).size(LAPTOP_WIDTH.dp, LAPTOP_HEIGHT.dp)

/**
 * The signal. It spreads while looking for a computer, and closes in on it when [share] goes to 0.
 * [single] shows one ring, for a connection that's coming back. Nothing passes below [end].
 */
@Composable
private fun Rings(centre: () -> Offset, share: () -> Float, single: () -> Float, end: () -> Float) {
  val look = LocalLook.current
  val time by rememberInfiniteTransition(label = "rings")
    .animateFloat(0f, 1f, infiniteRepeatable(tween(3400, easing = LinearEasing)), label = "time")
  Canvas(Modifier.fillMaxSize()) {
    val pen = Stroke(2.dp.toPx())
    val strength = share().coerceIn(0f, 1f)
    for (i in 0..3) {
      val along = (time + i / 4f) % 1f
      val radius = mix(96f, 130f + along * 230f, strength)
      val alpha = minOf(1f, along * 6) * (1 - along) * .75f * strength
      drawCircle(look.ring, radius.dp.toPx(), centre(), alpha, pen)
    }
    if (single() > 0f) {
      val alpha = single().coerceIn(0f, 1f) * minOf(1f, time * 6) * (1 - time)
      drawCircle(look.ring, mix(120f, 190f, time).dp.toPx(), centre(), alpha, pen)
    }
    val from = end()
    val fade = Brush.verticalGradient(listOf(look.back.copy(alpha = 0f), look.back), from, from + 34.dp.toPx())
    drawRect(fade, Offset(0f, from), Size(size.width, size.height - from))
  }
}

/** Round buttons on Home, which flatten into tabs while a feature is open. */
@Composable
private fun Features(
  isShown: Boolean,
  isOff: Boolean,
  current: Feature?,
  open: () -> Float,
  width: Float,
  floor: Float,
  onOpen: (Feature) -> Unit,
) {
  val look = LocalLook.current
  val all = Feature.ready
  val rise = glide(if (isShown) 1f else 0f, Motion.pop)
  if (!rise.isSeen()) return
  // The tabs lie on whatever the open feature has at the bottom: violet under Files, pale under
  // Clipboard. Remembered, so they keep their colour while the feature slides away.
  var last by remember { mutableStateOf(current) }
  if (current != null) last = current
  val isPale = last == Feature.Clipboard
  val ink = when {
    isPale -> look.text.copy(alpha = .8f)
    isOff -> look.greyText
    else -> VioletPale
  }
  for ((i, feature) in all.withIndex()) {
    val isCurrent = feature == current
    // One feature needs no tabs, so it just makes way.
    val flat = open().coerceIn(0f, 1f)
    val isGone = all.size == 1 && flat > .6f
    if (isGone) continue
    val source = remember { MutableInteractionSource() }
    Box(
      Modifier
        .size(76.dp, 100.dp)
        .graphicsLayer {
          val step = minOf(76.dp.toPx(), width / all.size)
          val home = width / 2 + (i - (all.size - 1) / 2f) * step
          val tab = (width - 20.dp.toPx()) / all.size * (i + .5f) + 10.dp.toPx()
          val up = rise.value
          translationX = mix(mix(width / 2, home, up), tab, if (all.size == 1) 0f else flat) - size.width / 2
          translationY = mix(floor - 128.dp.toPx(), floor - 78.dp.toPx(), flat) + 48.dp.toPx() * (1 - up)
          alpha = up.coerceIn(0f, 1f) * if (all.size == 1) (1 - flat * 2).coerceIn(0f, 1f) else 1f
        }
        // The word under it can be tapped too.
        .clickable(source, null, role = Role.Button) { onOpen(feature) },
      Alignment.TopCenter,
    ) {
      val patch = when {
        !isCurrent -> 0f
        isPale && !look.isDark -> .72f
        else -> .18f
      }
      val circle = lerp(look.circle, Color.White.copy(alpha = patch), flat)
      val resting = if (isOff) look.bodyAway else look.accent
      val tint = lerp(resting, if (isPale && isCurrent) look.accent else ink, flat)
      Box(
        Modifier
          .size(mix(64f, 60f, flat).dp, mix(64f, 32f, flat).dp)
          .clip(CircleShape)
          .background(circle)
          .indication(source, ripple()),
        Alignment.Center,
      ) {
        Icon(feature.icon, null, Modifier.size(mix(27f, 22f, flat).dp), tint)
      }
      Text(
        stringResource(feature.title),
        Modifier.padding(top = mix(72f, 36f, flat).dp),
        color = lerp(look.text, ink, flat),
        maxLines = 1,
        style = MaterialTheme.typography.bodySmall,
      )
    }
  }
}
