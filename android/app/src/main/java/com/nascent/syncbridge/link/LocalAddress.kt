package com.nascent.syncbridge.link

private const val START = "syncbridge://"

/**
 * Where a pairing code points, if that's a plain number address on a local network: the "10.",
 * "172.16." to "172.31.", "192.168." and "169.254." ones, and "fe80:" and "fc00:" to "fdff:".
 * Null for everything else: an address out on the internet, a name, or text that isn't a code.
 *
 * Nothing leaves the network, so every code has to pass this before it's used. A name is never
 * looked up, because looking it up would already ask the outside. This is stricter than the
 * engine, which reads the same text afterwards: what passes here means the same thing there.
 */
fun localHostOf(code: String): String? {
  val parts = code.trim().takeIf { it.startsWith(START) }?.removePrefix(START)?.split('/') ?: return null
  // The address, the computer's fingerprint and the secret. Nothing more and nothing less.
  if (parts.size != 3 || parts.any { it.isEmpty() }) return null
  val address = parts[0]
  return if (address.startsWith("[")) {
    val host = address.substringAfter('[').substringBefore("]:", "")
    host.takeIf { isPort(address.substringAfter("]:", "")) && isLocalV6(it) }
  } else {
    val host = address.substringBeforeLast(':', "")
    host.takeIf { isPort(address.substringAfterLast(':', "")) && isLocalV4(it) }
  }
}

private fun isNumber(text: String, longest: Int) = text.length in 1..longest && text.all { it in '0'..'9' }

private fun isPort(text: String) = isNumber(text, 5) && text.toInt() <= 65535

/** Four numbers with dots between, written the one usual way: no "010", which some read as 8. */
private fun isLocalV4(text: String): Boolean {
  val parts = text.split('.')
  if (parts.size != 4 || parts.any { !isNumber(it, 3) || it.length > 1 && it[0] == '0' }) return false
  val (first, second) = parts.map { it.toInt() }.also { all -> if (all.any { it > 255 }) return false }
  return when (first) {
    10 -> true
    172 -> second in 16..31
    192 -> second == 168
    169 -> second == 254
    else -> false
  }
}

/** Groups of hex digits with colons between, and "::" at most once. No zone and no dotted ending. */
private fun isLocalV6(text: String): Boolean {
  if (text.any { it !in '0'..'9' && it !in 'a'..'f' && it !in 'A'..'F' && it != ':' }) return false
  val halves = text.split("::")
  // One that starts with "::" starts with zeros, and those aren't local.
  if (halves.size > 2 || halves[0].isEmpty()) return false
  val groups = halves.flatMap { if (it.isEmpty()) emptyList() else it.split(':') }
  if (groups.any { it.length !in 1..4 }) return false
  if (if (halves.size == 2) groups.size > 7 else groups.size != 8) return false
  val first = groups[0].toInt(16)
  return first and 0xffc0 == 0xfe80 || first and 0xfe00 == 0xfc00
}
