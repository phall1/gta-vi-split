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

    func testPassingAMissionWritesAWorkoutAndReadsItBack() {
        tap("PRESS START")
        shot("phone")
        tap("HEALTH")
        tap("CONNECT HEALTH")
        answerHealthSheet(allow: true)
        see("Cleared")
        tap("Back")
        tap("MISSIONS")
        tap("Mission I: The Bank Job")
        shot("briefing")
        tap("START MISSION")
        tap("SET DONE")
        see("Lay low")
        shot("rest")
        tap("Skip rest")
        tap("SET DONE")
        tap("Skip rest")
        tap("Finish early")
        see("Logged to Apple Health", timeout: 20)
        shot("mission-passed-logged")
        tap("CONTINUE")
        tap("HEALTH")
        see("GTA VI Split: The Bank Job", timeout: 20)
        shot("health-read-back")
    }

    func testDenyingHealthKeepsTheGameRunning() {
        tap("PRESS START")
        tap("HEALTH")
        tap("CONNECT HEALTH")
        answerHealthSheet(allow: false)
        see("ACCESS DENIED")
        shot("health-denied")
        tap("Back")
        tap("MISSIONS")
        tap("Mission II: Rooftop Getaway")
        tap("START MISSION")
        tap("SET DONE")
        tap("Skip rest")
        tap("Finish early")
        see("Off the books")
        shot("mission-passed-offline")
    }
}
