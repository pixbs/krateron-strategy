import GameKit
import Network
import UIKit

/// Game Center. Nothing of it is touched before the game says `on`, for only then has the player tapped one of its keys.
@MainActor
final class Games {
    private struct Try: Codable {
        let score: Int
        /// The second since 1970 in which it stops counting.
        let until: Double
    }

    /// What this device knows about what was sent.
    private struct Kept: Codable {
        /// How far each one was when this device connected first: they get no banner. nil: it never did.
        var before: [String: Int]?
        /// How far Game Center has said it knows, `score` too.
        var sent: [String: Int] = [:]
        var tries: [Try] = []
    }

    private unowned let picture: PictureView
    private let store: UserDefaults
    private let steps: [String: Int]
    private var kept: Kept { didSet { store.set(try? JSONEncoder().encode(kept), forKey: "games") } }
    /// Whose progress this is. It stands beside the save, and has to go wherever the save goes.
    private var owner: String? {
        get { store.string(forKey: "player") }
        set { store.set(newValue, forKey: "player") }
    }
    /// How the switch stands. nil: the game has not said it yet.
    private var isOn: Bool?
    /// The last time the app did not come back from the call that connects: this start goes without it.
    private let hung: Bool
    private var wasCalled = false
    private var net: NWPathMonitor?
    private var hasNet = false
    /// All that was achieved, as the game said it last.
    private var far: [String: Int] = [:]
    /// What waits for its answer, and since when.
    private var asked: [String: Date] = [:]
    /// The last number for `game_service`.
    private var player: Int32 = 0
    /// The key that was tapped, until its screen opens.
    private var opens: (what: String, since: Date)?
    private var focus: Any?
    /// To sign in, up to iOS 18.
    private var window: UIViewController?
    /// The player's own tap has begun the connecting: its window comes at once.
    private var isAwaited = false
    private var watch: NSKeyValueObservation?
    private var wasOpen = false
    /// Hears who comes from Apple's Games app. It has to be held here.
    private var listener: NSObject?
    /// Somebody has come for the weekly planet, and does not see it yet.
    private var comes = false
    /// The last time somebody came, and whether Apple named the activity or only said that one waits.
    private var came: (named: Bool, since: Date)?

    init(_ picture: PictureView, _ store: UserDefaults) {
        self.picture = picture
        self.store = store
        kept = store.data(forKey: "games").flatMap { try? JSONDecoder().decode(Kept.self, from: $0) } ?? Kept()
        hung = store.bool(forKey: "connects")
        store.removeObject(forKey: "connects")
        let file = Bundle.main.url(forResource: "achievements", withExtension: "txt")
        let list = file.flatMap { try? String(contentsOf: $0, encoding: .utf8) } ?? ""
        let lines = list.split(separator: "\n").filter { !$0.hasPrefix("#") }.map { $0.split(separator: " ") }
        steps = Dictionary(uniqueKeysWithValues: lines.map { (String($0[0]), $0.count > 3 ? Int($0[3]) ?? 1 : 1) })
        game_service(1, 0)
        guard #available(iOS 26, *) else { return }
        let listener = Listener { @Sendable [weak self] in Task { @MainActor in self?.come(named: true) } }
        self.listener = listener
        // Neither of the two connects. The listener may hear of it only when the player is signed in, too late for one who
        // never was: so it asks too whether an activity waits.
        GKLocalPlayer.local.register(listener)
        GKGameActivity.checkPendingGameActivityExistence { @Sendable [weak self] isThere in
            if isThere { Task { @MainActor in self?.come(named: false) } }
        }
    }

    /// From a challenge or an activity: there is one of each, both lead to the weekly planet.
    private func come(named: Bool) {
        // The same one, said the second way: by now a try may have begun.
        if let last = came, last.named != named, last.since.timeIntervalSinceNow > -120 {
            came = nil
            return
        }
        came = (named, .now)
        comes = true
        picture.wake()
    }

    /// After each frame: `game_asks` and `game_achieved`.
    func hear(_ asks: String, _ achieved: String) {
        if asks.isEmpty && achieved.isEmpty && !comes { return }
        var isTapped = false
        for line in asks.split(separator: "\n") {
            let words = line.split(separator: " ")
            switch words[0] {
            case "never", "off":
                isOn = false
                opens = nil
            case "on":
                isTapped = isOn == false
                isOn = true
            case "anew":
                kept = Kept()
                owner = nil
                far = [:]
                asked = [:]
            case "achievements", "leaderboards", "leaderboard-week":
                isTapped = true
                opens = (String(line), .now)
                focus = UIAccessibility.focusedElement(using: .notificationVoiceOver)
            case "week":
                if let score = Int(words[1]), let until = Double(words[2]) {
                    kept.tries.append(Try(score: score, until: until))
                }
            default: break
            }
        }
        if !achieved.isEmpty {
            let lines = achieved.split(separator: "\n").map { $0.split(separator: " ") }
            far = Dictionary(uniqueKeysWithValues: lines.map { (String($0[0]), Int($0[1]) ?? 0) })
        }
        if comes {
            comes = false
            // Who is not connected is asked there, and only a yes gives "on".
            game_week()
            picture.wake()
            if isOn == true { isTapped = true }
        }
        if isTapped { tapped() }
        settle()
    }

    private func tapped() {
        if !wasCalled {
            isAwaited = true
            connect()
        } else if let window {
            self.window = nil
            picture.window?.rootViewController?.present(window, animated: true)
        } else if !GKLocalPlayer.local.isAuthenticated {
            // Who has once refused is not asked again by the handler. The screen of Apple says what is missing.
            open()
        }
    }

    /// Does what is due. Called whenever something may have changed, also when the app comes to the front: the handler of
    /// Game Center does not always say it.
    func settle() {
        if isOn == true {
            listen()
            if hasNet && !wasCalled && !hung { connect() }
        }
        let now = isOn == true ? who() : 0
        if now != player {
            player = now
            game_service(1, now)
            picture.wake()
        }
        guard now == 1 else { return }
        if kept.before == nil { kept.before = far }
        if hasNet { send() }
        open()
    }

    /// 0 nobody, 1 whose progress this is, 2 somebody else. The first one who comes gets it.
    private func who() -> Int32 {
        let me = GKLocalPlayer.local
        guard wasCalled, me.isAuthenticated, me.scopedIDsArePersistent() else { return 0 }
        if owner == nil { owner = me.gamePlayerID }
        return owner == me.gamePlayerID ? 1 : 2
    }

    private func listen() {
        guard net == nil else { return }
        let net = NWPathMonitor()
        self.net = net
        net.pathUpdateHandler = { @Sendable [weak self] path in
            let hasNet = path.status == .satisfied
            Task { @MainActor in
                self?.hasNet = hasNet
                self?.settle()
            }
        }
        Task {
            // By then the first picture is seen.
            try? await Task.sleep(for: .seconds(1))
            net.start(queue: .main)
        }
    }

    private func connect() {
        wasCalled = true
        // On iOS 26 this call may never come back, until the system ends the app.
        store.set(true, forKey: "connects")
        // It may be called on any thread: without @Sendable that ends the app.
        GKLocalPlayer.local.authenticateHandler = { @Sendable [weak self] window, error in
            let failed = error != nil
            Task { @MainActor in self?.answered(window, failed) }
        }
        store.removeObject(forKey: "connects")
    }

    private func answered(_ window: UIViewController?, _ failed: Bool) {
        self.window = window
        if failed { opens = nil }
        // At a start nothing lies over the game: the window waits for a tap.
        if window != nil && (isAwaited || opens != nil) { tapped() }
        isAwaited = false
        settle()
    }

    private func send() {
        let news = far.filter { id, far in steps[id] != nil && far > kept.sent[id, default: 0] }
        if !news.isEmpty && isFree("achievements") {
            let all = news.map { id, far in
                let achievement = GKAchievement(identifier: id), steps = steps[id] ?? 1
                achievement.percentComplete = 100 * Double(far) / Double(steps)
                achievement.showsCompletionBanner = kept.before?[id, default: 0] ?? 0 < steps
                return achievement
            }
            GKAchievement.report(all, withCompletionHandler: answer("achievements", news))
        }
        if let score = far["score"], score > kept.sent["score", default: 0], isFree("score") {
            submit(score, to: "score", answer("score", ["score": score]))
        }
        // Each one that is sent uses up a try of a challenge. So it goes out of the list before, and only an error brings
        // it back.
        let tries = kept.tries.filter { $0.until > Date.now.timeIntervalSince1970 }
        if !kept.tries.isEmpty { kept.tries = [] }
        for one in tries { submit(one.score, to: "week", answer("week", [:], again: one)) }
    }

    private func submit(_ score: Int, to board: String, _ answer: @escaping @Sendable ((any Error)?) -> Void) {
        GKLeaderboard.submitScore(
            score, context: 0, player: GKLocalPlayer.local, leaderboardIDs: [board], completionHandler: answer)
    }

    /// One at a time. Without an answer for a minute it counts as failed.
    private func isFree(_ what: String) -> Bool {
        if let since = asked[what], since.timeIntervalSinceNow > -60 { return false }
        asked[what] = .now
        return true
    }

    private func answer(_ what: String, _ sent: [String: Int], again: Try? = nil) -> @Sendable ((any Error)?) -> Void {
        let sender = owner
        return { [weak self] error in
            let failed = error != nil
            Task { @MainActor in
                guard let self else { return }
                self.asked[what] = nil
                // Meanwhile the game may have been started anew by somebody else.
                guard sender == self.owner else { return }
                if failed {
                    // What failed waits for the next change, or it would go round for ever.
                    if let again { self.kept.tries.append(again) }
                } else if !sent.isEmpty {
                    self.kept.sent.merge(sent, uniquingKeysWith: max)
                    self.settle()
                }
            }
        }
    }

    /// Whether a screen of Game Center lies over the game.
    var isOpen: Bool { watch != nil && GKAccessPoint.shared.isPresentingGameCenter }

    private func open() {
        guard let (what, since) = opens else { return }
        opens = nil
        // Who signs in much later does not expect it any more.
        guard since.timeIntervalSinceNow > -120 else { return }
        let point = GKAccessPoint.shared
        watch = watch ?? point.observe(\.isPresentingGameCenter) { @Sendable [weak self] _, _ in
            Task { @MainActor in self?.turned() }
        }
        if what == "leaderboard-week", #available(iOS 18, *) {
            point.trigger(leaderboardID: "week", playerScope: .global, timeScope: .allTime) { @Sendable in }
        } else {
            point.trigger(state: what == "achievements" ? .achievements : .leaderboards) { @Sendable in }
        }
    }

    private func turned() {
        guard isOpen != wasOpen else { return }
        wasOpen = isOpen
        picture.rest()
        if wasOpen { return }
        // VoiceOver goes on where it was.
        UIAccessibility.post(notification: .layoutChanged, argument: focus)
        focus = nil
        settle()
    }
}

@available(iOS 26, *)
private final class Listener: NSObject, GKLocalPlayerListener {
    private let come: @Sendable () -> Void

    init(_ come: @escaping @Sendable () -> Void) { self.come = come }

    func player(
        _ player: GKPlayer, wantsToPlay activity: GKGameActivity, completionHandler: @escaping @Sendable (Bool) -> Void
    ) {
        come()
        completionHandler(true)
    }
}
