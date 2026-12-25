package com.nascent.syncbridge

import androidx.compose.runtime.Composable
import com.nascent.syncbridge.link.Bridge

/** Only the debug app has a pretend computer. Here it's always the real thing. */
@Composable
fun TryOut(real: Bridge, content: @Composable (Bridge) -> Unit) = content(real)
