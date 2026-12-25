package com.nascent.syncbridge.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Computer

/** "your Mac", or "your computer" when it isn't one. */
@Composable
fun Computer?.inWords() =
  stringResource(if (this?.isMac == true) R.string.your_mac else R.string.your_computer)

/** The same, at the start of a sentence. */
@Composable
fun Computer?.atStart() = inWords().replaceFirstChar { it.uppercase() }
