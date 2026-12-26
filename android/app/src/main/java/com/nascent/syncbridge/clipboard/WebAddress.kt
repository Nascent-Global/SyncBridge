package com.nascent.syncbridge.clipboard

/** Longer than any address someone would copy to open it. */
private const val LONGEST = 2_000

/** A longer host doesn't fit on a card, and then its end, which is the part that counts, is out of sight. */
private const val LONGEST_HOST = 60

/**
 * The web address that a copied text is, or null if it isn't exactly one. Only then does its card
 * offer "Open".
 *
 * The text came from another device, so this only says yes to what can't mislead: http or https, a
 * plain host, and nothing but the ordinary letters and signs of an address. A space, a line break,
 * a mark that hides or turns text around, a letter that only looks like another one, or a name in
 * front of the host ("https://bank.example@evil.example") all mean no.
 */
fun webAddressIn(text: String): String? {
  val address = text.trim()
  if (address.length > LONGEST || address.any { it !in 'a'..'z' && it !in 'A'..'Z' && it !in '0'..'9' && it !in "-._~:/?#[]@!$&'()*+,;=%" }) return null
  val scheme = listOf("https://", "http://").firstOrNull { address.startsWith(it, ignoreCase = true) } ?: return null
  val place = address.drop(scheme.length).takeWhile { it != '/' && it != '?' && it != '#' }
  val host = place.substringBefore(':')
  if (place != host && !isPort(place.substringAfter(':'))) return null
  // The scheme in small letters, because Android only finds a browser for that.
  return if (isHost(host)) scheme + address.drop(scheme.length) else null
}

private fun isPort(text: String) = text.length in 1..5 && text.all { it in '0'..'9' } && text.toInt() in 1..65535

/** Names with dots between, or four numbers. No "@", "[" or "%" gets through here. */
private fun isHost(host: String): Boolean {
  if (host.length !in 1..LONGEST_HOST) return false
  val parts = host.split('.')
  if (parts.any { it.isEmpty() || it.first() == '-' || it.last() == '-' || it.any { c -> !c.isLetterOrDigit() && c != '-' } }) return false
  // Browsers read "2130706433" and "0x7f.1" as number addresses in disguise. Only the usual way of writing one passes.
  if (!parts.last().first().isDigit()) return true
  return parts.size == 4 && parts.all { it.length <= 3 && it.all(Char::isDigit) && it.toInt() <= 255 && (it.length == 1 || it[0] != '0') }
}
