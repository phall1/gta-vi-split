import UIKit

/// Effects in, host events out. The Rust core decides *what* should happen;
/// this file only knows *how* on iOS.
@MainActor
final class RustBridge {
    static let shared = RustBridge()

    private weak var view: UIView?
    private let health = HealthBridge()

    func attach(view: UIView) {
        self.view = view
        gvs_set_doorbell { Task { @MainActor in RustBridge.shared.drain() } }
        Task { await self.post(self.health.currentAccess()) }
        postClock()
        NotificationCenter.default.addObserver(forName: .NSSystemTimeZoneDidChange, object: nil, queue: .main) { _ in
            Task { @MainActor in RustBridge.shared.postClock() }
        }
        // Access can change in Settings while we're away; re-read it on return.
        NotificationCenter.default.addObserver(
            forName: UIApplication.willEnterForegroundNotification, object: nil, queue: .main
        ) { _ in
            Task { @MainActor in
                let bridge = RustBridge.shared
                bridge.post(await bridge.health.currentAccess())
            }
        }
    }

    func pause() { if let p = pointer { rune_ios_view_pause(p) } }
    func resume() { if let p = pointer { rune_ios_view_resume(p) } }

    private var pointer: UnsafeMutableRawPointer? {
        view.map { Unmanaged.passUnretained($0).toOpaque() }
    }

    /// Take every queued effect and perform it.
    func drain() {
        guard let raw = gvs_take_effects() else { return }
        defer { gvs_free_string(raw) }
        let data = Data(String(cString: raw).utf8)
        guard let effects = try? JSONSerialization.jsonObject(with: data) as? [[String: Any]] else { return }
        for effect in effects {
            perform(effect)
        }
    }

    private func perform(_ effect: [String: Any]) {
        switch effect["type"] as? String {
        case "request_health_access":
            Task { post(await health.requestAccess()) }
        case "read_health":
            Task { post(await health.read()) }
        case "save_workout":
            guard let w = effect["workout"] as? [String: Any], let workout = WorkoutExport(w) else { return }
            Task { post(await health.save(workout)) }
        case "open_settings":
            if let url = URL(string: UIApplication.openSettingsURLString) {
                UIApplication.shared.open(url)
            }
        default:
            break
        }
    }

    /// The in-game phone draws its own clock; it needs the local time zone.
    func postClock() {
        post(["type": "clock", "utc_offset": TimeZone.current.secondsFromGMT()])
    }

    /// A Shortcuts action changed the log: draw the reload now if the phone is on screen.
    func wake() {
        if let p = pointer { rune_ios_view_wake(p) }
    }

    /// Hand one HostEvent to Rust and wake Rune so poll() picks it up this frame.
    func post(_ event: [String: Any]) {
        guard let data = try? JSONSerialization.data(withJSONObject: event),
              let json = String(data: data, encoding: .utf8) else { return }
        _ = json.withCString { gvs_post_event($0) }
        if let p = pointer { rune_ios_view_wake(p) }
    }
}
