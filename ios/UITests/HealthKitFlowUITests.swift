import XCTest

/// End-to-end on the simulator: real Rune UI (reached through its
/// accessibility tree), the real HealthKit permission sheet, a real
/// HKWorkout written and read back. Run from a fresh install
/// (`scripts/sim-e2e.sh` uninstalls first); each test is one scenario.
final class HealthKitFlowUITests: XCTestCase {
    private let app = XCUIApplication()

    override func setUp() {
        continueAfterFailure = false
        app.launch()
    }

    private func element(_ label: String) -> XCUIElement {
        app.descendants(matching: .any).matching(NSPredicate(format: "label == %@", label)).firstMatch
    }

    private func tap(_ label: String, timeout: TimeInterval = 10) {
        let e = element(label)
        XCTAssertTrue(e.waitForExistence(timeout: timeout), "\(label) never appeared.\n\(app.debugDescription)")
        e.tap()
    }

    private func see(_ label: String, timeout: TimeInterval = 10) {
        let e = app.descendants(matching: .any).matching(NSPredicate(format: "label CONTAINS[c] %@", label)).firstMatch
        XCTAssertTrue(e.waitForExistence(timeout: timeout), "\(label) never appeared.\n\(app.debugDescription)")
    }

    private func shot(_ name: String) {
        let a = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        a.name = name
        a.lifetime = .keepAlways
        add(a)
    }

    /// The system Health sheet: turn everything on (or leave it off) and confirm.
    private func answerHealthSheet(allow: Bool) {
        let allOn = app.descendants(matching: .any).matching(NSPredicate(format: "label == 'Turn On All'")).firstMatch
        XCTAssertTrue(allOn.waitForExistence(timeout: 20), "Health sheet never appeared.\n\(app.debugDescription)")
        sleep(2) // the sheet slides in over the app; let it settle before the screenshot
        shot("health-sheet")
        if allow {
            allOn.tap()
        }
        let confirm = app.buttons[allow ? "Allow" : "Don’t Allow"]
        let fallback = app.buttons[allow ? "Allow" : "Don't Allow"]
        (confirm.exists ? confirm : fallback).tap()
        // After "Don't Allow" iOS explains you can change it later in Health.
        let alert = app.alerts["Health Access"]
        if alert.waitForExistence(timeout: 5) {
            shot("health-later-alert")
            alert.buttons.firstMatch.tap()
        }
    }

    /// Done criterion 9: a cold launch lands on today's lift; one tap logs a
    /// prefilled set and the rest timer starts. Counts the taps.
    func testColdLaunchToALoggedSetIsOneTap() {
        var taps = 0
        let logSet = element("LOG SET")
        XCTAssertTrue(logSet.waitForExistence(timeout: 15), "launch didn't land on today's lift.\n\(app.debugDescription)")
        see("BENCH PRESS")
        shot("cold-launch")
        logSet.tap()
        taps += 1
        // Rune's rest card flattens into its children in UIKit; the countdown carries the id.
        let rest = app.descendants(matching: .any).matching(identifier: "rest-clock").firstMatch
        XCTAssertTrue(rest.waitForExistence(timeout: 5), "rest timer didn't start.\n\(app.debugDescription)")
        see("1/12 SETS")
        shot("one-tap-logged")
        XCTAssertLessThanOrEqual(taps, 2)
        print("TAPS FROM COLD LAUNCH TO A LOGGED SET: \(taps)")
    }

    private func tapPrefix(_ prefix: String) {
        let e = app.descendants(matching: .any).matching(NSPredicate(format: "label BEGINSWITH %@", prefix)).firstMatch
        XCTAssertTrue(e.waitForExistence(timeout: 10), "\(prefix)… never appeared.\n\(app.debugDescription)")
        e.tap()
    }

    func testFinishingASessionWritesAWorkoutAndReadsItBack() {
        shot("gym")
        tap("Back")
        tap("Health")
        tap("CONNECT HEALTH")
        answerHealthSheet(allow: true)
        see("READING APPLE HEALTH")
        tap("Back")
        tap("Splitster")
        tap("LOG SET")
        XCTAssertTrue(app.descendants(matching: .any).matching(identifier: "rest-clock").firstMatch.waitForExistence(timeout: 5))
        shot("rest")
        tap("LOG SET")
        tap("Finish")
        see("SAVED TO APPLE HEALTH", timeout: 20)
        shot("session-saved")
        tap("Back")
        tap("Health")
        see("GTA VI Split: Day 1 · Bench", timeout: 20)
        shot("health-read-back")
        tap("Back")
        shot("home")
        tapPrefix("Gainzline")
        // Coach answers the session with one of copy::COACH_DONE (picked by seed).
        let reply = app.descendants(matching: .any).matching(NSPredicate(format:
            "label CONTAINS ' sets' OR label CONTAINS ' lb' OR label BEGINSWITH 'Logged' OR label BEGINSWITH 'That'")).firstMatch
        XCTAssertTrue(reply.waitForExistence(timeout: 10), "Coach never answered the session.\n\(app.debugDescription)")
        shot("texts")
    }

    func testDenyingHealthKeepsTheGymWorking() {
        tap("Back")
        tap("Health")
        tap("CONNECT HEALTH")
        answerHealthSheet(allow: false)
        see("NOT CONNECTED")
        shot("health-denied")
        tap("Back")
        tap("Splitster")
        tap("LOG SET")
        tap("Finish")
        see("NOT IN APPLE HEALTH")
        shot("session-offline")
    }
}
