import UIKit

/// The thinnest possible UIKit shell: one window, one view controller, one Rune view.
@main
final class AppDelegate: UIResponder, UIApplicationDelegate {
    func application(
        _ application: UIApplication,
        configurationForConnecting connectingSceneSession: UISceneSession,
        options: UIScene.ConnectionOptions
    ) -> UISceneConfiguration {
        let config = UISceneConfiguration(name: "Default", sessionRole: connectingSceneSession.role)
        config.delegateClass = SceneDelegate.self
        return config
    }
}

final class SceneDelegate: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?

    func scene(_ scene: UIScene, willConnectTo session: UISceneSession, options: UIScene.ConnectionOptions) {
        guard let windowScene = scene as? UIWindowScene else { return }
        let window = UIWindow(windowScene: windowScene)
        window.rootViewController = RuneController()
        window.makeKeyAndVisible()
        self.window = window
        #if DEBUG
        DispatchQueue.main.asyncAfter(deadline: .now() + 1) { IntentSmoke.runIfAsked() }
        #endif
    }
}

/// Hosts the Rust-built RuneView and wires the effect bridge to it.
final class RuneController: UIViewController {
    // The in-game phone has its own status bar, so the real one stays out of the way.
    override var prefersStatusBarHidden: Bool { true }
    override var prefersHomeIndicatorAutoHidden: Bool { true }
    override var preferredStatusBarStyle: UIStatusBarStyle { .lightContent }

    override func loadView() {
        guard let raw = gvs_create_view() else {
            view = UIView()
            return
        }
        let runeView = Unmanaged<UIView>.fromOpaque(raw).takeRetainedValue()
        runeView.accessibilityIdentifier = "rune-root"
        view = runeView
        RustBridge.shared.attach(view: runeView)
    }

    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)
        RustBridge.shared.resume()
    }

    override func viewDidDisappear(_ animated: Bool) {
        super.viewDidDisappear(animated)
        RustBridge.shared.pause()
    }
}
