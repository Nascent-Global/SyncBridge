package com.nascent.syncbridge.share

import android.content.Context
import android.net.Uri

/**
 * Whether an address that another app names can be one that the other app itself may read. Android
 * opens an address with whatever right SyncBridge has. So without this, any app could name a file
 * that only SyncBridge was let into, and have it sent.
 *
 * SyncBridge has two such rights of its own, and this leaves out everything that could use them:
 *
 * - The folder someone chose for screenshots. Android gives that right for a "tree", and it only
 *   counts for an address whose path begins with that word, after taking the path apart as [path] is
 *   here. So no address that begins with it gets in, whoever it says it belongs to.
 * - Its own providers. [authority] can have a user in front, as in "0@name", which Android cuts off
 *   at the last "@" before it looks for the provider. The same is done here first.
 *
 * What an app shares in earnest is a plain address of its own, or one that it was lent.
 */
internal fun canBeLent(scheme: String?, authority: String?, path: List<String>, ourPackage: String): Boolean {
  val owner = authority?.substringAfterLast('@').orEmpty()
  val isOurs = owner.equals(ourPackage, ignoreCase = true) || owner.startsWith("$ourPackage.", ignoreCase = true)
  return scheme == "content" && owner.isNotEmpty() && !isOurs && !path.firstOrNull().equals("tree", ignoreCase = true)
}

/** Every address that comes from outside goes through here before it's opened: what's shared, and what's on the clipboard. */
internal fun Uri.canBeLentTo(context: Context) = isHierarchical && canBeLent(scheme, authority, pathSegments, context.packageName)
