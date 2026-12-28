package com.nascent.syncbridge.first

import com.nascent.syncbridge.R
import com.nascent.syncbridge.settings.Need
import com.nascent.syncbridge.settings.Phone
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The first start: which steps a phone has, how each line stands, what the way on is called, what's filled, how far it is, and where Back leads. */
class FirstStartTest {
  /** A new phone with Android 17 and a camera, before anyone allowed anything. */
  private val new = Phone(
    android = 37, reachesNetwork = false, connectsByItself = false, isRestricted = false, notifies = false, staysAwake = false,
    hasAutostart = false, autostartOpened = null, wantsAlerts = false, readsAlerts = false, hasCamera = true, sees = false, asksOver = false,
    seesWhatIsInFront = false,
  )

  /** The same phone with everything allowed. */
  private val all = new.copy(reachesNetwork = true, notifies = true, staysAwake = true, readsAlerts = true, sees = true, asksOver = true, seesWhatIsInFront = true)

  private fun on(step: Step, phone: Phone = new, tried: Set<Need> = emptySet(), hasFolder: Boolean = false) = lines(step, phone, tried, hasFolder)
  private fun asked(step: Step, phone: Phone = new) = on(step, phone).map { it.ask }
  private fun how(step: Step, phone: Phone = new, tried: Set<Need> = emptySet(), hasFolder: Boolean = false) = on(step, phone, tried, hasFolder).map { it.how }

  @Test
  fun `a new phone has five steps, each with the lines of what it's for`() {
    assertEquals(Step.entries, stepsFor(new, emptySet(), hasFolder = false))
    assertEquals(listOf(Ask.Network, Ask.Camera), asked(Step.Find))
    assertEquals(listOf(Ask.Notices, Ask.Battery), asked(Step.Closed))
    assertEquals(listOf(Ask.ReadAlerts), asked(Step.Alerts))
    assertEquals(listOf(Ask.Over, Ask.Usage), asked(Step.Over))
    assertEquals(listOf(Ask.Folder), asked(Step.Shots))
  }

  @Test
  fun `a line is only there on a phone that has the thing`() {
    assertEquals("Android 16 has no question about the network", listOf(Ask.Camera), asked(Step.Find, new.copy(android = 36, reachesNetwork = true)))
    assertEquals("No camera", listOf(Ask.Network), asked(Step.Find, new.copy(hasCamera = false)))
    assertEquals("A maker with a page of its own", listOf(Ask.Notices, Ask.Battery, Ask.Autostart), asked(Step.Closed, new.copy(hasAutostart = true)))
    assertEquals("Set to stop the app in the background", listOf(Ask.Background, Ask.Notices, Ask.Battery), asked(Step.Closed, new.copy(isRestricted = true)))
  }

  @Test
  fun `a step with nothing left to allow isn't shown, and the count goes by the rest`() {
    val old = new.copy(android = 36, reachesNetwork = true, hasCamera = false)
    assertEquals("Neither way to the computer has a question", Step.entries - Step.Find, stepsFor(old, emptySet(), hasFolder = false))
    assertEquals(2 to 4, progress(Step.Alerts, stepsFor(old, emptySet(), hasFolder = false)))
    assertEquals("Alerts are allowed already", Step.entries - Step.Alerts, stepsFor(new.copy(readsAlerts = true), emptySet(), hasFolder = false))
    assertEquals("A folder is chosen already", Step.entries - Step.Shots, stepsFor(new, emptySet(), hasFolder = true))
    assertEquals("Everything is allowed", emptyList<Step>(), stepsFor(all, emptySet(), hasFolder = true))
    // A maker's page that was opened is all that can be known about it.
    val vivo = all.copy(hasAutostart = true)
    assertEquals(listOf(Step.Closed), stepsFor(vivo, emptySet(), hasFolder = true))
    assertEquals(emptyList<Step>(), stepsFor(vivo.copy(autostartOpened = 1), emptySet(), hasFolder = true))
  }

  @Test
  fun `how far it is counts from one`() {
    assertEquals(1 to 5, progress(Step.Find, Step.entries))
    assertEquals(2 to 5, progress(Step.Closed, Step.entries))
    assertEquals(5 to 5, progress(Step.Shots, Step.entries))
  }

  @Test
  fun `a line stands as nobody answered, allowed, a no once, or refused for good`() {
    assertEquals(listOf(How.Open, How.Open), how(Step.Find))
    assertEquals(listOf(How.Allowed, How.Open), how(Step.Find, new.copy(reachesNetwork = true)))
    assertEquals(listOf(How.No, How.Open), how(Step.Find, tried = setOf(Need.Network)))
    assertEquals(listOf(How.Never, How.Never), how(Step.Find, new.copy(refused = setOf(Need.Network, Need.Camera)), setOf(Need.Network, Need.Camera)))
    assertEquals("What was allowed after a no is allowed", listOf(How.Allowed, How.Open), how(Step.Find, new.copy(reachesNetwork = true), setOf(Need.Network)))
    // Come back from one of Android's pages without switching it on.
    assertEquals(listOf(How.No, How.Open), how(Step.Over, tried = setOf(Need.Over)))
    assertEquals(listOf(How.Open), how(Step.Shots))
    assertEquals(listOf(How.Allowed), how(Step.Shots, hasFolder = true))
  }

  @Test
  fun `a page that can't be checked never says allowed`() {
    val vivo = new.copy(hasAutostart = true, notifies = true, staysAwake = true)
    assertEquals(listOf(How.Allowed, How.Allowed, How.Open), how(Step.Closed, vivo))
    val opened = on(Step.Closed, vivo.copy(autostartOpened = 1_700_000_000_000))
    assertEquals(Stood(Ask.Autostart, How.Opened, R.string.open, 1_700_000_000_000), opened.last())
    // After a visit the step is done, and its way on is "Next". It still has its button.
    assertTrue(isDone(opened))
    assertEquals(WayOn.Next, wayOn(opened))
    assertNull(filled(opened))
  }

  @Test
  fun `the button says what happens next`() {
    fun buttons(step: Step, phone: Phone = new) = on(step, phone).map { it.button }
    assertEquals(listOf(R.string.go_on, R.string.go_on), buttons(Step.Find))
    assertEquals(listOf(R.string.go_on, R.string.allow), buttons(Step.Closed))
    assertEquals(listOf(R.string.go_on), buttons(Step.Alerts))
    assertEquals(listOf(R.string.open_settings, R.string.open_settings), buttons(Step.Over))
    assertEquals(listOf(R.string.shots_choose), buttons(Step.Shots))
    // Refused for good, only Android's settings help.
    assertEquals(listOf(R.string.open_settings, R.string.go_on), buttons(Step.Find, new.copy(refused = setOf(Need.Network))))
    // What's allowed has none.
    assertEquals(listOf(null, R.string.go_on), buttons(Step.Find, new.copy(reachesNetwork = true)))
  }

  @Test
  fun `the filled button is the first line nobody has answered, or else the way on`() {
    assertEquals(Ask.Network, filled(on(Step.Find)))
    assertEquals("It moves to the next one", Ask.Camera, filled(on(Step.Find, new.copy(reachesNetwork = true))))
    assertEquals("A no turns its button quiet", Ask.Camera, filled(on(Step.Find, tried = setOf(Need.Network))))
    assertEquals("Battery is still unanswered", Ask.Battery, filled(on(Step.Closed, tried = setOf(Need.Notices))))
    assertNull("Nothing unanswered: the way on is the filled one", filled(on(Step.Find, tried = setOf(Need.Network, Need.Camera))))
    assertNull(filled(on(Step.Find, new.copy(reachesNetwork = true, sees = true))))
    // A maker's page has the filled button until it was opened once.
    val vivo = new.copy(hasAutostart = true, notifies = true, staysAwake = true)
    assertEquals(Ask.Autostart, filled(on(Step.Closed, vivo)))
  }

  @Test
  fun `the way on is Not now until everything on the step is allowed, and then Next`() {
    assertEquals(WayOn.NotNow, wayOn(on(Step.Find)))
    assertEquals(WayOn.NotNow, wayOn(on(Step.Find, new.copy(reachesNetwork = true))))
    assertEquals(WayOn.NotNow, wayOn(on(Step.Find, tried = setOf(Need.Network, Need.Camera))))
    assertEquals(WayOn.Next, wayOn(on(Step.Find, new.copy(reachesNetwork = true, sees = true))))
    assertEquals(WayOn.Next, wayOn(on(Step.Shots, hasFolder = true)))
  }

  @Test
  fun `the drawing's shape says how the step stands`() {
    assertEquals(Standing.Open, standing(on(Step.Find)))
    assertEquals("One is allowed, one had a no", Standing.Open, standing(on(Step.Find, new.copy(reachesNetwork = true), setOf(Need.Camera))))
    assertEquals("One is unanswered", Standing.Open, standing(on(Step.Find, tried = setOf(Need.Network))))
    assertEquals(Standing.Allowed, standing(on(Step.Find, new.copy(reachesNetwork = true, sees = true))))
    assertEquals("Nothing is allowed and nothing is unanswered", Standing.No, standing(on(Step.Find, tried = setOf(Need.Network, Need.Camera))))
    assertEquals(Standing.No, standing(on(Step.Over, tried = setOf(Need.Over, Need.Usage))))
  }

  @Test
  fun `it goes on by itself when the step's last thing was just allowed`() {
    val before = on(Step.Find, new.copy(reachesNetwork = true))
    val after = on(Step.Find, new.copy(reachesNetwork = true, sees = true))
    assertTrue(goesOnByItself(before, after, listens = false))
    assertFalse("Someone who listens taps Next", goesOnByItself(before, after, listens = true))
    assertFalse("Come back to a step that's done: it doesn't run away again", goesOnByItself(null, after, listens = false))
    assertFalse("Nothing changed", goesOnByItself(after, after, listens = false))
    assertFalse("Something is still open", goesOnByItself(on(Step.Find), before, listens = false))
    assertFalse("A no is no reason to go on", goesOnByItself(on(Step.Find), on(Step.Find, tried = setOf(Need.Network, Need.Camera)), listens = false))
  }

  @Test
  fun `a step with a page that can't be checked never goes on by itself`() {
    val vivo = new.copy(hasAutostart = true, notifies = true)
    val before = on(Step.Closed, vivo.copy(autostartOpened = 1))
    val after = on(Step.Closed, vivo.copy(autostartOpened = 1, staysAwake = true))
    assertTrue(isDone(after))
    assertFalse(goesOnByItself(before, after, listens = false))
  }

  @Test
  fun `what's off after a no has its sentence, except where nothing that's on waits for it`() {
    assertEquals(R.string.without_network, Ask.Network.without)
    assertEquals(R.string.without_camera, Ask.Camera.without)
    assertEquals(R.string.without_notices, Ask.Notices.without)
    assertEquals(R.string.without_battery, Ask.Battery.without)
    assertEquals(R.string.without_read, Ask.ReadAlerts.without)
    assertEquals(Ask.Over.without, Ask.Usage.without)
    for (ask in listOf(Ask.Autostart, Ask.Folder, Ask.Background)) assertNull("$ask", ask.without)
  }

  @Test
  fun `every line of the Permissions page is on a step, once`() {
    val asks = Step.entries.flatMap { it.asks }
    assertEquals(Ask.entries.toSet(), asks.toSet())
    assertEquals(asks.size, asks.toSet().size)
    // "Connect by itself" is a switch, and it's on "All set".
    assertEquals(Need.entries.toSet() - Need.ByItself, Ask.entries.mapNotNull { it.need }.toSet())
  }

  @Test
  fun `the way on leads through the steps this phone has, to All set`() {
    val steps = listOf(Step.Closed, Step.Over)
    assertEquals(Place.At(Step.Closed), Place.Welcome.next(steps))
    assertEquals(Place.At(Step.Over), Place.At(Step.Closed).next(steps))
    assertEquals(Place.AllSet, Place.At(Step.Over).next(steps))
    assertEquals("A phone with nothing to allow", Place.AllSet, Place.Welcome.next(emptyList()))
  }

  @Test
  fun `going on twice from the same step goes on once`() {
    val steps = listOf(Step.Closed, Step.Over, Step.Shots)
    val from = Place.At(Step.Closed)
    // A tap on "Next" in the moment the app goes on by itself.
    val once = onward(from, from, steps)
    assertEquals(Place.At(Step.Over), once)
    assertEquals("The second one finds the step left already", once, onward(once, from, steps))
    // The same at the end, and on Welcome.
    assertEquals(Place.AllSet, onward(Place.AllSet, Place.At(Step.Shots), steps))
    assertEquals(Place.At(Step.Closed), onward(Place.At(Step.Closed), Place.Welcome, steps))
    // Each step's own way on still works after it.
    assertEquals(Place.At(Step.Shots), onward(once, once, steps))
  }

  @Test
  fun `Back is one step back, and on Welcome it leaves the app`() {
    val steps = listOf(Step.Closed, Step.Over)
    assertNull(Place.Welcome.back(steps))
    assertEquals(Place.Welcome, Place.At(Step.Closed).back(steps))
    assertEquals(Place.At(Step.Closed), Place.At(Step.Over).back(steps))
    assertEquals(Place.At(Step.Over), Place.AllSet.back(steps))
    assertEquals(Place.Welcome, Place.AllSet.back(emptyList()))
  }

  @Test
  fun `the app opens on the step it was left on`() {
    val steps = Step.entries - Step.Find
    for (place in listOf(Place.Welcome, Place.AllSet) + steps.map(Place::At)) assertEquals(place, placeFrom(place.toText(), steps))
    assertEquals("Nothing was kept", Place.Welcome, placeFrom(null, steps))
    assertEquals("A step this phone doesn't have", Place.Welcome, placeFrom("Find", steps))
    assertEquals(Place.Welcome, placeFrom("Somewhere", steps))
    assertEquals(steps, stepsFrom(steps.toText()))
    assertNull("Nobody has started", stepsFrom(null))
    assertEquals("In their order, whatever was written", listOf(Step.Find, Step.Shots), stepsFrom("Shots,Glass,Find"))
  }

  @Test
  fun `someone who had a computer before there was a first start gets one page, once, if something is missing`() {
    assertTrue(seesPageAfterUpdate(isDone = false, owes = false, isMissing = true))
    assertFalse("Nothing is missing, so it doesn't come at all", seesPageAfterUpdate(isDone = false, owes = false, isMissing = false))
    // It's theirs until "Done" or Back, also when everything on it was allowed meanwhile.
    assertTrue(seesPageAfterUpdate(isDone = true, owes = true, isMissing = true))
    assertTrue(seesPageAfterUpdate(isDone = true, owes = true, isMissing = false))
    // After "Done" it never comes again, whatever is taken away later.
    assertFalse(seesPageAfterUpdate(isDone = true, owes = false, isMissing = true))
  }

  @Test
  fun `someone who went through the first start never gets the page after an update`() {
    for (isMissing in listOf(true, false)) assertFalse(seesPageAfterUpdate(isDone = true, owes = false, isMissing))
  }

  @Test
  fun `the drawing is large with one line under it, and smaller with more or with large text`() {
    assertEquals(200, drawingSize(1, isTextLarge = false))
    assertEquals(148, drawingSize(2, isTextLarge = false))
    assertEquals(132, drawingSize(3, isTextLarge = false))
    assertEquals(132, drawingSize(1, isTextLarge = true))
  }

  @Test
  fun `what moves in a drawing starts at its first picture and rests at its last`() {
    assertEquals(30f, through(30f, 62f, 106f, 0f), 0f)
    assertEquals(62f, through(30f, 62f, 106f, .5f), 0f)
    assertEquals(106f, through(30f, 62f, 106f, 1f), 0f)
    assertEquals(0f, between(.8f, 1f, .5f), 0f)
    assertEquals(.5f, between(.8f, 1f, .9f), .001f)
    assertEquals(1f, between(.8f, 1f, 1.2f), 0f)
    // Every step has a drawing of its own, and only the sheet over the home screen is quicker.
    assertEquals(Step.entries.size, Step.entries.map { it.story }.toSet().size)
    for (story in Story.entries) assertEquals("$story", if (story == Story.Over) 300 else 600, story.lasts)
    assertEquals(listOf(Story.Welcome, Story.Closed, Story.Shots), Story.entries.filter { it.hasPaper })
  }
}
