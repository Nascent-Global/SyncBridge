package com.nascent.syncbridge

import androidx.compose.runtime.Composable
import com.nascent.syncbridge.first.FirstStart
import com.nascent.syncbridge.link.Bridge

/** Only the debug app has a pretend computer, and a way to see the [first] start again. Here it's always the real thing. */
@Composable
fun TryOut(real: Bridge, @Suppress("UNUSED_PARAMETER") first: FirstStart, content: @Composable (Bridge) -> Unit) = content(real)
