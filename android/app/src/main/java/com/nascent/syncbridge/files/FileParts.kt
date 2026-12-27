package com.nascent.syncbridge.files

import android.net.Uri
import android.text.format.Formatter
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.OpenMultipleDocuments
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.GenericShape
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Computer
import com.nascent.syncbridge.link.Transfer
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.InPlainSight
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.isTextLarge
import com.nascent.syncbridge.ui.rememberInSight
import com.nascent.syncbridge.ui.theme.LocalLook

/** Opens Android's file picker when it's called, and gives [onPicked] what was chosen, if anything was. */
@Composable
fun filePicker(onPicked: (List<Uri>) -> Unit): () -> Unit {
  val picker = rememberLauncherForActivityResult(OpenMultipleDocuments()) { files -> if (files.isNotEmpty()) onPicked(files) }
  return { picker.launch(arrayOf("*/*")) }
}

@Composable
internal fun short(bytes: Long): String = Formatter.formatShortFileSize(LocalContext.current, bytes)

@Composable
internal fun progress(bytes: Long, size: Long) = stringResource(R.string.file_moving, short(bytes), short(size))

/** How big something is that's offered, and from which computer. */
@Composable
fun sizeFrom(offer: Transfer, computer: Computer?): String {
  // A folder also says how much is in it.
  val files = offer.files ?: return stringResource(R.string.size_from, short(offer.size), computer.inWords())
  return pluralStringResource(R.plurals.files_size_from, files, files, short(offer.size), computer.inWords())
}

/** Longer names than this are shortened in the middle. */
private const val LONG_NAME = 80

/**
 * A file's name as the screens show it. Its ending always shows, because that says what kind of
 * file it is: a very long name loses its middle, and marks that turn the direction of writing
 * around, which can make "exe.gpj" out of an ending, are left out.
 */
fun readable(name: String): String {
  val plain = name.filterNot { it.isISOControl() || it in '\u202A'..'\u202E' || it in '\u2066'..'\u2069' || it == '\u200E' || it == '\u200F' || it == '\u061C' }
  return if (plain.length <= LONG_NAME) plain else plain.take(50) + "…" + plain.takeLast(28)
}

/** The drawing that fits a folder, or a file's name. */
fun drawingFor(file: Transfer): ImageVector = if (file.files != null) Drawings.Folder else drawingFor(file.name)

private fun drawingFor(name: String): ImageVector = when (name.substringAfterLast('.', "").lowercase()) {
  "jpg", "jpeg", "png", "gif", "webp", "heic", "avif", "svg", "bmp", "raw", "dng" -> Drawings.Image
  "mp4", "mov", "mkv", "webm", "avi", "m4v", "3gp" -> Drawings.Film
  "mp3", "m4a", "flac", "wav", "ogg", "opus", "aac" -> Drawings.Music
  "zip", "gz", "tar", "7z", "rar", "xz", "apk", "dmg" -> Drawings.Zip
  else -> Drawings.Text
}

/** A sheet with its corner cut off. */
private val PaperShape: Shape = GenericShape { size, _ ->
  val round = size.width / 6
  val cut = size.width * .3f
  moveTo(round, 0f)
  lineTo(size.width - cut, 0f)
  lineTo(size.width, cut)
  lineTo(size.width, size.height - round)
  quadraticTo(size.width, size.height, size.width - round, size.height)
  lineTo(round, size.height)
  quadraticTo(0f, size.height, 0f, size.height - round)
  lineTo(0f, round)
  quadraticTo(0f, 0f, round, 0f)
}

/** One paper with a drawing on it. [modifier] says how big it is. */
@Composable
fun Paper(drawing: ImageVector, modifier: Modifier, back: Color, tint: Color) {
  Box(modifier.background(back, PaperShape), Alignment.Center) {
    Icon(drawing, null, Modifier.size(44.dp), tint)
  }
}

/**
 * The two answers to a question that comes unasked, equally wide. With large text one goes below the
 * other. [about] is which question it is. A yes only counts once that one was in sight for a moment,
 * because a tap that was already on its way was meant for what was there before. The button looks
 * and feels like always meanwhile, as the ones under the pairing number do. A no always counts.
 * [quiet] is the ground of "No thanks", and [quietText] its words when they aren't the page's.
 */
@Composable
fun OfferAnswers(
  about: Any,
  quiet: Color,
  height: Dp,
  modifier: Modifier = Modifier,
  yesWords: Int = R.string.take_it,
  quietText: Color = LocalLook.current.text,
  onAnswer: (Boolean) -> Unit,
) {
  InPlainSight()
  val isInSight = rememberInSight(about)
  val no = @Composable { room: Modifier ->
    PillButton(stringResource(R.string.no_thanks), room, quiet, quietText, height, side = 8.dp) { onAnswer(false) }
  }
  val yes = @Composable { room: Modifier ->
    PillButton(stringResource(yesWords), room, height = height, side = 8.dp) { if (isInSight()) onAnswer(true) }
  }
  if (isTextLarge(1.6f)) {
    Column(modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp)) {
      yes(Modifier.fillMaxWidth())
      no(Modifier.fillMaxWidth())
    }
  } else {
    Row(modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp)) {
      no(Modifier.weight(1f))
      yes(Modifier.weight(1f))
    }
  }
}
