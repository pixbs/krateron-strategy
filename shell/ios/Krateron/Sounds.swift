import AVFoundation

/// The files of shell/sounds, ready to play by name.
@MainActor
final class Sounds {
    let music = Music()
    private static let most = 3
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

    /// `percent`: 103 is 3 percent higher. A player keeps the pitch when it is faster, so the file says another rate:
    /// samples and bytes a second are two numbers of 4 bytes, from byte 24 on.
    private static func player(_ name: String, percent: UInt32 = 100) -> AVAudioPlayer? {
        guard let file = Bundle.main.url(forResource: name, withExtension: "wav"),
              var sound = try? Data(contentsOf: file), sound.count > 44 else { return nil }
        if percent != 100 {
            let rate = (0..<4).reduce(UInt32(0)) { $0 | UInt32(sound[24 + $1]) << UInt32(8 * $1) } * percent / 100
            // A sample has 2 bytes.
            for (at, number) in [(24, rate), (28, 2 * rate)] {
                for byte in 0..<4 { sound[at + byte] = UInt8(truncatingIfNeeded: number >> UInt32(8 * byte)) }
            }
        }
        let player = try? AVAudioPlayer(data: sound)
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

    /// Lines of the game: a name, behind it "half" if it is half as loud, "load" if it is for later, and a
    /// number if it is higher or lower: 103 is 3 percent higher.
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
            let percent = line.split(separator: " ").last.flatMap { UInt32($0) }
            let key = percent.map { "\(name) \($0)" } ?? name
            if let percent, loaded[key] == nil { loaded[key] = Self.player(name, percent: percent) }
            guard let player = loaded[key] else { continue }
            voices.removeAll { !$0.isPlaying || $0 === player }
            if voices.count == Self.most {
                // Down to nothing in 5 ms, for a sound that is cut off clicks.
                voices.removeFirst().setVolume(0, fadeDuration: 0.005)
            }
            voices.append(player)
            player.volume = line.contains(" half") ? 0.5 : 1
            player.currentTime = 0
            player.play()
            if name == "win" || name == "loss" { music.stepBack(player.duration) }
        }
    }
}
