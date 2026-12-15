import XCTest

/// Paced, human-speed flows for screen recording (`promo/record.sh` runs
/// `xcrun simctl io booted recordVideo` around these). Not part of the e2e gate.
final class PromoUITests: XCTestCase {
    private let app = XCUIApplication()

    override func setUp() {
        continueAfterFailure = true
        app.launch()
    }

    private func tap(_ label: String, pause: TimeInterval = 0.9) {
        let e = app.descendants(matching: .any).matching(NSPredicate(format: "label == %@", label)).firstMatch
        if e.waitForExistence(timeout: 10) { e.tap() }
        Thread.sleep(forTimeInterval: pause)
    }

    /// Clip 1: "WASTED". Straight into a mission, two sets, then bail.
    func testPromoWasted() {
        Thread.sleep(forTimeInterval: 1.2)
        tap("PRESS START", pause: 1.0)
        tap("MISSIONS", pause: 0.8)
        tap("Mission III: Highway Pursuit", pause: 1.2)
        tap("START MISSION", pause: 1.0)
        tap("LB up", pause: 0.3)
        tap("LB up", pause: 0.3)
        tap("SET DONE", pause: 1.6)
        tap("Skip rest", pause: 0.6)
        tap("SET DONE", pause: 1.0)
        tap("Skip rest", pause: 0.6)
        tap("Bail", pause: 1.4)
        tap("I'm out (WASTED)", pause: 3.0)
    }

    /// Clip 2: "MISSION PASSED". Connect Health, run a mission, get logged.
    func testPromoPassed() {
        Thread.sleep(forTimeInterval: 1.0)
        tap("PRESS START", pause: 0.8)
        tap("HEALTH", pause: 0.8)
        tap("CONNECT HEALTH", pause: 1.5)
        let allOn = app.descendants(matching: .any).matching(NSPredicate(format: "label == 'Turn On All'")).firstMatch
        if allOn.waitForExistence(timeout: 15) {
            allOn.tap()
            Thread.sleep(forTimeInterval: 0.6)
            app.buttons["Allow"].tap()
        }
        Thread.sleep(forTimeInterval: 1.2)
        tap("Back", pause: 0.8)
        tap("Radio: FLEX FM 98.6. Tap to change station", pause: 0.7)
        tap("Radio: REP CITY RADIO 101.1. Tap to change station", pause: 0.9)
        tap("MISSIONS", pause: 0.8)
        tap("Mission I: The Bank Job", pause: 1.4)
        tap("START MISSION", pause: 1.0)
        for _ in 0..<3 {
            tap("SET DONE", pause: 1.2)
            tap("Skip rest", pause: 0.5)
        }
        tap("Finish early", pause: 4.0)
        tap("CONTINUE", pause: 0.8)
        tap("RAP SHEET", pause: 2.5)
    }
}
