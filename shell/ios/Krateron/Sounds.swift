import AVFoundation

/// The files of shell/sounds, ready to play by name.
@MainActor
final class Sounds {
    private static let most = 2
    private var loaded: [String: AVAudioPlayer] = [:]
    /// Who plays now, the oldest first.
    private var voices: [AVAudioPlayer] = []
    /// The notes of who speaks. A note that comes again while it rings gets one player more.
    private var notes: [String: [AVAudioPlayer]] = [:]

    init() {
        // Mixes with the player's own music and obeys the silent switch.
        try? AVAudioSession.sharedInstance().setCategory(.ambient)
        for file in Bundle.main.urls(forResourcesWithExtension: "wav", subdirectory: nil) ?? [] {
            let name = file.deletingPathExtension().lastPathComponent
            // The notes of a voice wait until the game says who will speak.
            if !name.hasPrefix("voice-") { loaded[name] = Self.player(name) }
        }
    }

    private static func player(_ name: String) -> AVAudioPlayer? {
        guard let file = Bundle.main.url(forResource: name, withExtension: "wav") else { return nil }
        let player = try? AVAudioPlayer(contentsOf: file)
        player?.prepareToPlay()
        return player
    }

    /// A letter of who speaks: beside the others, and over by itself.
    private func speak(_ name: String) {
        guard let players = notes[name] else { return }
        if let free = players.first(where: { !$0.isPlaying }) {
            free.play()
        } else if let more = Self.player(name) {
            notes[name]?.append(more)
            more.play()
        }
    }

    /// Lines of the game: a name, behind it "half" if it is half as loud, "load" if it is for later.
    func play(_ lines: [Substring]) {
        for line in lines {
            let name = String(line.prefix { $0 != " " })
            if line.hasSuffix(" load") {
                if notes[name] == nil { notes[name] = Self.player(name).map { [$0] } }
                continue
            }
            if name.hasPrefix("voice-") {
                speak(name)
                continue
            }
            guard let player = loaded[name] else { continue }
            voices.removeAll { !$0.isPlaying || $0 === player }
            if voices.count == Self.most {
                // Down to nothing in 5 ms, for a sound that is cut off clicks.
                voices.removeFirst().setVolume(0, fadeDuration: 0.005)
            }
            voices.append(player)
            player.volume = line.hasSuffix(" half") ? 0.5 : 1
            player.currentTime = 0
            player.play()
        }
    }
}
