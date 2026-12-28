package com.nascent.syncbridge.settings

import androidx.annotation.StringRes
import com.nascent.syncbridge.R

/** From this version on, Android asks before an app may reach the local network. */
internal const val ASKS_ABOUT_NETWORK = 37

/** What the lines on the Permissions page are for. They're in groups by this. */
enum class Purpose(@param:StringRes val title: Int) {
  Reach(R.string.perm_group_reach),
  Closed(R.string.perm_group_closed),
  Alerts(R.string.perm_group_alerts),
  Code(R.string.perm_group_code),
  Extra(R.string.perm_group_extra),
}

/**
 * Everything the phone may have to allow, in the order the page lists it. [why] is one sentence. It
 * has the computer's name in it, or for [Autostart] the phone's maker.
 */
enum class Need(val purpose: Purpose, @param:StringRes val title: Int, @param:StringRes val why: Int) {
  Network(Purpose.Reach, R.string.perm_network, R.string.perm_network_why),
  ByItself(Purpose.Closed, R.string.setting_by_itself, R.string.perm_by_itself_why),
  Background(Purpose.Closed, R.string.perm_background, R.string.perm_background_why),
  Notices(Purpose.Closed, R.string.perm_notices, R.string.perm_notices_why),
  Battery(Purpose.Closed, R.string.perm_battery, R.string.perm_battery_why),
  Autostart(Purpose.Closed, R.string.perm_autostart, R.string.perm_autostart_why),
  ReadAlerts(Purpose.Alerts, R.string.perm_read, R.string.perm_read_why),
  Camera(Purpose.Code, R.string.perm_camera, R.string.perm_camera_why),
  Over(Purpose.Extra, R.string.perm_over, R.string.perm_over_why),
  Usage(Purpose.Extra, R.string.perm_usage, R.string.perm_usage_why),
}

/** How one of them stands. */
sealed interface Allowance {
  data object Allowed : Allowance
  data object NotYet : Allowance

  /** The app can't know. It only knows when it last opened the page for it, if it ever did. */
  data class Opened(val at: Long?) : Allowance
}

/** One line of the page. [button] is null when there's nothing left to do. */
data class Permission(val need: Need, val answer: Allowance, @param:StringRes val button: Int?)

/** How this phone stands, as far as it says. The lines, their count and Home's card all come from here. */
data class Phone(
  val android: Int,
  val reachesNetwork: Boolean,
  val connectsByItself: Boolean,
  /** Someone set this phone to stop the app in the background. */
  val isRestricted: Boolean,
  val notifies: Boolean,
  val staysAwake: Boolean,
  /** Whether the maker of this phone has a page for starting by itself, and when it was last opened from here. */
  val hasAutostart: Boolean,
  val autostartOpened: Long?,
  /** Whether alerts are switched on in the app, and whether the phone lets it read them. */
  val wantsAlerts: Boolean,
  val readsAlerts: Boolean,
  val hasCamera: Boolean,
  val sees: Boolean,
  /** Whether the app may open something while it's closed, and whether it may see that the home screen is showing. */
  val asksOver: Boolean,
  val seesWhatIsInFront: Boolean,
  /** What Android doesn't ask about any more, because it was refused twice. Only its settings help then. */
  val refused: Set<Need> = emptySet(),
)

/** Every line that this phone has. One is never left out because it was refused. */
internal fun permissions(phone: Phone): List<Permission> = Need.entries.mapNotNull { need ->
  fun yesOrNo(isAllowed: Boolean) = if (isAllowed) Allowance.Allowed else Allowance.NotYet
  val answer = when (need) {
    Need.Network -> if (phone.android >= ASKS_ABOUT_NETWORK) yesOrNo(phone.reachesNetwork) else null
    Need.ByItself -> yesOrNo(phone.connectsByItself)
    // Only there while it's in the way. On other phones nobody has to think about it.
    Need.Background -> if (phone.isRestricted) Allowance.NotYet else null
    Need.Notices -> yesOrNo(phone.notifies)
    Need.Battery -> yesOrNo(phone.staysAwake)
    Need.Autostart -> if (phone.hasAutostart) Allowance.Opened(phone.autostartOpened) else null
    Need.ReadAlerts -> yesOrNo(phone.readsAlerts)
    Need.Camera -> if (phone.hasCamera) yesOrNo(phone.sees) else null
    Need.Over -> yesOrNo(phone.asksOver)
    Need.Usage -> yesOrNo(phone.seesWhatIsInFront)
  }
  answer?.let { Permission(need, it, if (it == Allowance.Allowed) null else button(need, phone)) }
}

/** Whether Android still has a question of its own for this, or only a page in its settings. */
internal fun canAsk(need: Need, phone: Phone) = need !in phone.refused && when (need) {
  Need.Network -> phone.android >= ASKS_ABOUT_NETWORK
  // Before Android 13 there's no question about notifications.
  Need.Notices -> phone.android >= 33
  Need.Camera -> true
  else -> false
}

/** The button says what happens next. */
private fun button(need: Need, phone: Phone) = when (need) {
  Need.Network, Need.Notices, Need.Camera -> if (canAsk(need, phone)) R.string.go_on else R.string.open_settings
  Need.ByItself, Need.Battery -> R.string.allow
  Need.Autostart -> R.string.open
  Need.ReadAlerts -> R.string.go_on
  Need.Background, Need.Over, Need.Usage -> R.string.open_settings
}

/**
 * What the page after an update lists: every line of this phone that isn't allowed yet. "Connect
 * by itself" is never one of them: it's a switch that someone chose, not something the phone
 * allows, and their switches stay as they left them. A page that can't be checked is one until it
 * was opened once.
 */
internal fun afterUpdate(phone: Phone) = permissions(phone).filter {
  it.need != Need.ByItself && it.answer != Allowance.Allowed && (it.answer as? Allowance.Opened)?.at == null
}

/** How many are allowed, of how many. What the app can't know isn't in either number. */
internal fun count(lines: List<Permission>): Pair<Int, Int> {
  val known = lines.filter { it.answer !is Allowance.Opened }
  return known.count { it.answer == Allowance.Allowed } to known.size
}

/**
 * What's in the way of something that's switched on, the most important first. Home's card names
 * the first one. The camera is never here, because it's asked for when it's used. Neither are the two
 * that let a question open by itself: they're offered, and nothing that's switched on waits for them.
 */
internal fun missing(phone: Phone): List<Permission> {
  val needed = buildList {
    add(Need.Network)
    if (phone.connectsByItself) addAll(listOf(Need.Background, Need.Notices, Need.Battery))
    if (phone.wantsAlerts) add(Need.ReadAlerts)
  }
  val lines = permissions(phone).filter { it.answer == Allowance.NotYet }.associateBy { it.need }
  return needed.mapNotNull { lines[it] }
}

/** What came of asking Android. */
internal enum class Asked {
  Allowed,

  /** It can be asked once more. */
  No,

  /** That was the second no. From now on only Android's settings help. */
  NoForGood,

  /** Android said no by itself, without a question on the screen. So the tap has done nothing yet. */
  Unseen,

  /** The question was put away without an answer: going back, or a tap beside it. That isn't a no, and Android doesn't count it as one. */
  PutAway,
}

/** Nobody reads a question and answers it faster than this, in milliseconds. */
private const val AT_ONCE = 400L

/**
 * What an answer from Android means. It never says that it won't ask any more, only whether an
 * explanation is due, which is so after the first no and at no other time: [before] is that
 * before the question and [after] after it, and [took] how long the answer took. A no changes
 * that. A question that was only put away leaves it as it was.
 */
internal fun asked(isAllowed: Boolean, before: Boolean, after: Boolean, took: Long) = when {
  isAllowed -> Asked.Allowed
  before && !after -> Asked.NoForGood
  !before && after -> Asked.No
  !before && took < AT_ONCE -> Asked.Unseen
  else -> Asked.PutAway
}
