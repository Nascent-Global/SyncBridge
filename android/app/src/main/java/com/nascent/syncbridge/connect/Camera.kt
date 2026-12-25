package com.nascent.syncbridge.connect

import android.util.Log
import android.util.Size
import androidx.camera.compose.CameraXViewfinder
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.Preview
import androidx.camera.core.SurfaceRequest
import androidx.camera.core.resolutionselector.ResolutionSelector
import androidx.camera.core.resolutionselector.ResolutionStrategy
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.lifecycle.awaitInstance
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.LocalLifecycleOwner
import java.util.concurrent.Executors
import kotlinx.coroutines.awaitCancellation

/** Enough to read a code from an arm's length, and quick to search. */
private val SHARP_ENOUGH = Size(1280, 720)

/**
 * Shows what the back camera sees, and calls [onText] with whatever QR codes say. The camera is
 * on for as long as this is on screen.
 */
@Composable
fun Camera(modifier: Modifier = Modifier, onText: (String) -> Unit) {
  val context = LocalContext.current
  val owner = LocalLifecycleOwner.current
  val tell by rememberUpdatedState(onText)
  var picture by remember { mutableStateOf<SurfaceRequest?>(null) }

  LaunchedEffect(owner) {
    val cameras = ProcessCameraProvider.awaitInstance(context)
    val preview = Preview.Builder().build().apply { setSurfaceProvider { picture = it } }
    val size = ResolutionStrategy(SHARP_ENOUGH, ResolutionStrategy.FALLBACK_RULE_CLOSEST_HIGHER_THEN_LOWER)
    val reading = ImageAnalysis.Builder()
      // Reading takes longer than the camera needs for the next picture. Skip those in between.
      .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
      .setResolutionSelector(ResolutionSelector.Builder().setResolutionStrategy(size).build())
      .build()
    val thread = Executors.newSingleThreadExecutor()
    val reader = CodeReader()
    reading.setAnalyzer(thread) { image ->
      image.use {
        // The first plane is the brightness, which is all a QR code needs.
        val plane = it.planes[0]
        val grey = ByteArray(plane.buffer.remaining()).also(plane.buffer::get)
        val text = reader.read(grey, plane.rowStride, it.width, it.height)
        if (text != null) context.mainExecutor.execute { tell(text) }
      }
    }
    try {
      cameras.bindToLifecycle(owner, CameraSelector.DEFAULT_BACK_CAMERA, preview, reading)
      awaitCancellation()
    } catch (error: IllegalArgumentException) {
      Log.w("SyncBridge", "This phone has no camera on its back", error)
    } finally {
      cameras.unbind(preview, reading)
      thread.shutdown()
    }
  }

  picture?.let { CameraXViewfinder(it, modifier, contentScale = ContentScale.Crop) }
}
