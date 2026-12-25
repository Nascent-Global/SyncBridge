package com.nascent.syncbridge

import androidx.annotation.StringRes
import androidx.compose.ui.graphics.vector.ImageVector
import com.nascent.syncbridge.ui.Icons

/** What you can do together with your computer. A feature shows up once it works. */
enum class Feature(@param:StringRes val title: Int, val isReady: Boolean, icon: Lazy<ImageVector>) {
  Files(R.string.files, true, lazy { Icons.Files }),
  Clipboard(R.string.clipboard, false, lazy { Icons.Clipboard }),
  Alerts(R.string.alerts, false, lazy { Icons.Alerts }),
  Trackpad(R.string.trackpad, false, lazy { Icons.Trackpad }),
  Slides(R.string.slides, false, lazy { Icons.Slides });

  val icon by icon

  companion object {
    val ready = entries.filter { it.isReady }
  }
}
