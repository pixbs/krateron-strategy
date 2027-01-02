import UIKit

@main
final class AppDelegate: UIResponder, UIApplicationDelegate {}

/// Starts the game and keeps its text. `-scene <name>` behind the launch command shows one scene.
final class SceneDelegate: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?
    private var picture: PictureView?
    /// nil in a scene.
    private var cloud: Cloud?

    func scene(_ scene: UIScene, willConnectTo session: UISceneSession, options: UIScene.ConnectionOptions) {
        guard let scene = scene as? UIWindowScene else { return }
        let kept = UserDefaults.standard
        // What the system chose of CFBundleLocalizations. A new choice in Settings starts the app anew.
        write(Bundle.main.preferredLocalizations.joined(separator: ","))
        game_language()
        write(kept.string(forKey: "scene") ?? "")
        let single = kept.string(forKey: "scene") != nil && game_start_scene()
        if !single {
            write(kept.string(forKey: "game") ?? "")
            game_start()
        }
        let picture = PictureView { [weak self] in
            if single { return }
            kept.set($0, forKey: "game")
            self?.cloud?.saved()
        }
        self.picture = picture
        if !single {
            picture.games = Games(picture, kept)
            cloud = Cloud(
                kept, NSUbiquitousKeyValueStore.default, forget: { [weak picture] in picture?.games?.hear("anew", "") },
                wake: { [weak picture] in picture?.wake() })
            // Nobody waits for the answer: the game runs on, and hears nothing unless a tester plays.
            Task { [weak picture] in
                guard await Tester.plays() else { return }
                game_tester()
                picture?.wake()
            }
        }
        let window = UIWindow(windowScene: scene)
        window.rootViewController = Controller(picture)
        window.makeKeyAndVisible()
        self.window = window
    }

    func sceneWillEnterForeground(_ scene: UIScene) {
        picture?.isBehind = false
        picture?.games?.settle()
    }

    func sceneDidEnterBackground(_ scene: UIScene) {
        cloud?.send()
        picture?.isBehind = true
    }

    func sceneDidDisconnect(_ scene: UIScene) {
        picture?.end()
    }
}

private final class Controller: UIViewController {
    private let picture: PictureView

    init(_ picture: PictureView) {
        self.picture = picture
        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) { nil }

    override func loadView() { view = picture }
    override var prefersStatusBarHidden: Bool { true }
}

/// Hands a text to the game.
func write(_ text: String) {
    let bytes = Array(text.utf8)
    game_text(bytes.count).update(from: bytes, count: bytes.count)
}
