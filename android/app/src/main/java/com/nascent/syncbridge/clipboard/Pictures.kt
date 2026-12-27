package com.nascent.syncbridge.clipboard

/** What a picture's first bytes say it is. */
internal enum class Kind { Png, Jpeg, Other }

internal fun kindOf(bytes: ByteArray): Kind = when {
  bytes.startsWith(0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A) -> Kind.Png
  bytes.startsWith(0xFF, 0xD8, 0xFF) -> Kind.Jpeg
  else -> Kind.Other
}

private fun ByteArray.startsWith(vararg these: Int) = size >= these.size && these.indices.all { this[it] == these[it].toByte() }

/**
 * The longest side and the most points of a picture that's opened here, even if only to show it
 * small. Some have to be unpacked whole for that: an interlaced PNG takes up to 8 bytes for each
 * point, and a progressive JPEG up to 6. At this limit that's 200 MB for a moment, and never more.
 * The largest screen anyone copies from today has 20 million points.
 */
private const val LONGEST_SIDE = 30_000
internal const val MOST_POINTS = 25_000_000L

/**
 * Whether a picture this large may be opened. A few kilobytes can say that they're a picture of a
 * billion points, and opening one of those takes all the memory there is.
 */
internal fun mayOpen(wide: Int, high: Int) = wide in 1..LONGEST_SIDE && high in 1..LONGEST_SIDE && wide.toLong() * high <= MOST_POINTS

/** How many points become one, so that the shorter side is still at least [side]. Android wants a power of two. */
internal fun shrinkBy(wide: Int, high: Int, side: Int): Int {
  var by = 1
  while (minOf(wide, high) / (by * 2) >= side) by *= 2
  return by
}
