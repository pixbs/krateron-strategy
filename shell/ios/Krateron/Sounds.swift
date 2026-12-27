import AVFoundation

/// The files of shell/sounds, ready to play by name.
@MainActor
final class Sounds {
    private static let most = 2
    private var loaded: [String: AVAudioPlayer] = [:]
    /// Who plays now, the oldest first.
    private var voices: [AVAudioPlayer] = []

    init() {
        // Mixes with the player's own music and obeys the silent switch.
        try? AVAudioSession.sharedInstance().setCategory(.ambient)
        for file in Bundle.main.urls(forResourcesWithExtension: "wav", subdirectory: nil) ?? [] {
            let player = try? AVAudioPlayer(contentsOf: file)
            player?.prepareToPlay()
            loaded[file.deletingPathExtension().lastPathComponent] = player
        }
    }

    /// Lines of the game: a name, and "half" behind it if it is half as loud.
    func play(_ lines: [Substring]) {
        for line in lines {
            guard let name = line.split(separator: " ").first, let player = loaded[String(name)] else { continue }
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
