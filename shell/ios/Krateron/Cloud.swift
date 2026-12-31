import Foundation

/// What is used of the store in iCloud.
protocol Shelf: AnyObject {
    /// Somebody is signed in to iCloud. Without that the store is only on this device.
    var isSignedIn: Bool { get }
    func string(forKey key: String) -> String?
    func set(_ text: String?, forKey key: String)
    func synchronize() -> Bool
}

extension NSUbiquitousKeyValueStore: Shelf {
    var isSignedIn: Bool { FileManager.default.ubiquityIdentityToken != nil }
}

/// One progress on all devices of a player, in the iCloud of the player. Without iCloud nobody notices anything: the save
/// on the device is the main one.
///
/// There lie `save`, what `game_progress` hands out, `player`, whose progress it is in Game Center with the round it
/// belongs to, `0 G:1234`, and for each device a mark `device-<id>`. A mark that iCloud had kept and that is missing means
/// that this is the iCloud of somebody else: the progress of two people never becomes one. Here `cloud` is that id, and
/// `cloud-kept` says that iCloud had it.
@MainActor
final class Cloud {
    /// iCloud takes a few changes a minute.
    static let pause = Duration.seconds(15)

    private let kept: UserDefaults
    private let shelf: any Shelf
    /// What was sent to Game Center belongs to a round that is over.
    private let forget: () -> Void
    /// The game has something to draw or to save.
    private let wake: () -> Void
    private var isStranger = false
    /// iCloud has answered, or somebody was signed in and the mark was still there at the next start. What is written before
    /// may be thrown away there.
    private var isSure: Bool {
        get { kept.bool(forKey: "cloud-kept") }
        set { kept.set(newValue, forKey: "cloud-kept") }
    }
    private var waits: Task<Void, Never>?

    init(_ kept: UserDefaults, _ shelf: any Shelf, forget: @escaping () -> Void, wake: @escaping () -> Void) {
        (self.kept, self.shelf, self.forget, self.wake) = (kept, shelf, forget, wake)
        NotificationCenter.default.addObserver(
            forName: NSUbiquitousKeyValueStore.didChangeExternallyNotification, object: nil, queue: .main
        ) { [weak self] news in
            let reason = news.userInfo?[NSUbiquitousKeyValueStoreChangeReasonKey] as? Int
            MainActor.assumeIsolated { self?.changed(reason) }
        }
        _ = shelf.synchronize()
        if kept.string(forKey: "cloud") == nil {
            begin()
        } else if hasMark {
            if shelf.isSignedIn { isSure = true }
        } else if isSure {
            tell(stranger: true)
        } else {
            // There was no iCloud yet.
            mark()
        }
        join()
        // What was won before there was iCloud goes out too.
        saved()
    }

    /// The game has a new text to keep. What of it travels goes out a little later.
    func saved() {
        if isStranger && !game_is_stranger() {
            // It was started anew: from here on it belongs to who is signed in now.
            isStranger = false
            begin()
            join()
        }
        guard waits == nil else { return }
        waits = Task { [weak self] in
            try? await Task.sleep(for: Self.pause)
            if !Task.isCancelled { self?.send() }
        }
    }

    /// At once, when the app leaves the screen too.
    func send() {
        waits?.cancel()
        waits = nil
        if isStranger { return }
        let lines = read(game_progress()).split(separator: "\n", maxSplits: 2, omittingEmptySubsequences: false)
        if lines.count == 3 {
            shelf.set(String(lines[2]), forKey: "save")
            if isSure {
                game_written()
                wake()
            }
        }
        // The first one of a round stays.
        let round = round(of: kept.string(forKey: "game"))
        if let own = kept.string(forKey: "player"), round == self.round(of: shelf.string(forKey: "save")),
            player(of: round) == nil
        {
            shelf.set("\(round) \(own)", forKey: "player")
        }
    }

    private func changed(_ reason: Int?) {
        if reason == NSUbiquitousKeyValueStoreQuotaViolationChange { return }
        if hasMark {
            if isStranger { tell(stranger: false) }
        } else if isSure && reason != NSUbiquitousKeyValueStoreServerChange {
            tell(stranger: true)
        } else if !isStranger {
            // It was written before iCloud answered, or the player has emptied his iCloud.
            mark()
        }
        if isStranger { return }
        // Somebody has signed in: the first download is still to come.
        if reason != NSUbiquitousKeyValueStoreAccountChange { isSure = true }
        join()
        send()
    }

    /// The save from there comes in. None there: the game hands out its own once more.
    private func join() {
        let there = shelf.string(forKey: "save") ?? ""
        if isStranger || there.isEmpty && !isSure { return }
        let here = kept.string(forKey: "game") ?? ""
        let (theirs, ours) = (round(of: there), round(of: here))
        if theirs > ours && here.split(separator: "\n").contains("outside") {
            // Started anew on another device, maybe by another player.
            forget()
            kept.set(player(of: theirs), forKey: "player")
        } else if theirs >= ours && kept.string(forKey: "player") == nil {
            kept.set(player(of: theirs), forKey: "player")
        }
        write(there)
        game_join()
        wake()
    }

    private func tell(stranger: Bool) {
        isStranger = stranger
        game_stranger(stranger)
        wake()
    }

    /// The first start with this iCloud.
    private func begin() {
        isSure = false
        kept.set(UUID().uuidString, forKey: "cloud")
        mark()
    }

    private var place: String { "device-" + (kept.string(forKey: "cloud") ?? "") }
    private var hasMark: Bool { shelf.string(forKey: place) != nil }
    private func mark() { shelf.set("1", forKey: place) }

    /// How often the game was started anew in this save.
    private func round(of save: String?) -> Int {
        let line = save?.split(separator: "\n").first { $0.hasPrefix("round ") }
        return line.flatMap { Int($0.dropFirst(6)) } ?? 0
    }

    /// Whose progress lies there, if it is that of this round.
    private func player(of round: Int) -> String? {
        let words = shelf.string(forKey: "player")?.split(separator: " ", maxSplits: 1) ?? []
        return words.count == 2 && Int(words[0]) == round ? String(words[1]) : nil
    }
}
