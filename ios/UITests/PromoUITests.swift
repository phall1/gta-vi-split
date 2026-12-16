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

    /// Clip 1: "one tap". Cold launch, log sets, the rest timer, finish, the coach's text.
    func testPromoOneTap() {
        Thread.sleep(forTimeInterval: 2.5)
        tap("LOG SET", pause: 2.4)
        tap("LB up", pause: 0.3)
        tap("LB up", pause: 0.6)
        tap("LOG SET", pause: 1.6)
        tap("LOG SET", pause: 1.2)
        tap("Finish", pause: 3.5)
        tap("Back", pause: 1.0)
        let texts = app.descendants(matching: .any).matching(NSPredicate(format: "label BEGINSWITH 'Gainzline'")).firstMatch
        if texts.waitForExistence(timeout: 5) { texts.tap() }
        Thread.sleep(forTimeInterval: 3.0)
    }

    /// Clip 2: Apple Health. Connect, log, finish, read it back.
    func testPromoHealth() {
        Thread.sleep(forTimeInterval: 1.0)
        tap("Back", pause: 0.8)
        tap("Health", pause: 0.8)
        tap("CONNECT HEALTH", pause: 1.5)
        let allOn = app.descendants(matching: .any).matching(NSPredicate(format: "label == 'Turn On All'")).firstMatch
        if allOn.waitForExistence(timeout: 15) {
            allOn.tap()
            Thread.sleep(forTimeInterval: 0.6)
            app.buttons["Allow"].tap()
        }
        Thread.sleep(forTimeInterval: 1.5)
        tap("Back", pause: 0.8)
        tap("Splitster", pause: 1.0)
        for _ in 0..<3 {
            tap("LOG SET", pause: 1.2)
        }
        tap("Finish", pause: 3.5)
        tap("Back", pause: 0.8)
        tap("Health", pause: 3.0)
    }
}
