package com.nascent.syncbridge.link

/*
 * A web address that the computer would like opened here. The engine checked it already: http or
 * https, a plain host of at most 60 letters, and nothing that hides or misleads.
 */

/** The host in an [address] that the engine checked, whole and as it stands there. */
internal fun hostIn(address: String) =
  address.substringAfter("://").takeWhile { it != '/' && it != '?' && it != '#' }.substringBefore(':')

/** What someone should know about an address before saying yes, besides where it leads. */
internal enum class Beware {
  /** This phone itself. */
  ThisPhone,

  /** Something on this network, like a router. A page from outside could use that to change it. */
  ThisNetwork,

  /** It isn't encrypted. */
  NotEncrypted,
}

/** All that's true of it, the most important first. */
internal fun beware(address: String): List<Beware> = buildList {
  val host = hostIn(address).lowercase()
  val numbers = host.split('.').mapNotNull { it.toIntOrNull() }.takeIf { it.size == 4 && host.count { c -> c == '.' } == 3 }
  when {
    host == "localhost" || host.endsWith(".localhost") || numbers?.first() == 127 || numbers?.first() == 0 -> add(Beware.ThisPhone)
    numbers != null && isLocal(numbers) || isLocalName(host) -> add(Beware.ThisNetwork)
  }
  if (address.startsWith("http://", ignoreCase = true)) add(Beware.NotEncrypted)
}

private fun isLocal(numbers: List<Int>): Boolean {
  val (a, b) = numbers
  return a == 10 || a == 192 && b == 168 || a == 172 && b in 16..31 || a == 169 && b == 254 || a == 100 && b in 64..127
}

/** A name without a dot, or one that only means something at home. */
private fun isLocalName(host: String) = '.' !in host || listOf(".local", ".lan", ".home", ".internal", ".home.arpa", ".intranet").any(host::endsWith)

/**
 * Whether "Open" may stand on the notification. Android cuts a long title off, and the end of a host
 * is the part that says where it leads. How much fits isn't known, so it's only there when it surely
 * does: a short host, on a screen of the usual width, and text no larger than usual. The sheet shows
 * all of it always. It also asks when there's something to say about the address.
 */
internal fun fitsNotification(address: String, textSize: Float, wideDp: Int) =
  hostIn(address).length <= 20 && textSize <= 1f && wideDp >= 360 && beware(address).isEmpty()

/** The web address in a [text] that was shared, if there's exactly one. Browsers often put the page's title before it. [check] is the engine's. */
internal fun addressIn(text: String, check: (String) -> String?): String? =
  check(text) ?: text.split(Regex("\\s+")).filter { it.startsWith("http://", true) || it.startsWith("https://", true) }.singleOrNull()?.let(check)
