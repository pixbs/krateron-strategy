import AVFoundation

/// The files of shell/sounds, ready to play by name.
@MainActor
final class Sounds {
    private var loaded: [String: AVAudioPlayer] = [:]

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
            player.volume = line.hasSuffix(" half") ? 0.5 : 1
            player.currentTime = 0
            player.play()
        }
    }
}
