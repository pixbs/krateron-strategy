import AVFoundation
import OSLog
import UIKit

/// The one song that the game names, in a loop. The game makes it when it is named.
@MainActor
final class Music {
    private final class Song {
        let text: String
        let wave: AVAudioPCMBuffer
        let node = AVAudioPlayerNode()
        var strength = 0.0

        init(_ text: String, _ wave: AVAudioPCMBuffer) {
            self.text = text
            self.wave = wave
        }
    }

    /// How loud, and how much of that is left while a win or a loss sounds.
    private static let loud = 0.6, least = 1.0 / 7
    /// Seconds: from one song to the next, to silence, a step back, and back again.
    private static let over = 1.5, off = 0.05, back = 0.1, again = 0.8

    private let engine = AVAudioEngine()
    /// What the game named last, and what of it is to be heard: nothing while another app plays music.
    private var named = "", asked = ""
    private var others = AVAudioSession.sharedInstance().secondaryAudioShouldBeSilencedHint
    private var playing: Song?
    private var leaving: [(song: Song, seconds: Double)] = []
    /// What is left of the strength, and until when it is less.
    private var left = 1.0, until = 0.0
    private var fading: Task<Void, Never>?

    init() {
        listen(UIApplication.didBecomeActiveNotification) { $0.wake() }
        listen(UIApplication.didEnterBackgroundNotification) { $0.engine.pause() }
        listen(AVAudioSession.interruptionNotification) { $0.wake() }
        listen(AVAudioSession.silenceSecondaryAudioHintNotification) { $0.wake() }
        listen(.AVAudioEngineConfigurationChange) { $0.wake() }
    }

    private func listen(_ name: Notification.Name, _ act: @escaping @MainActor (Music) -> Void) {
        NotificationCenter.default.addObserver(forName: name, object: nil, queue: .main) { [weak self] note in
            // A call that begins has stopped the engine already. Its end is what counts.
            let kind = note.userInfo?[AVAudioSessionInterruptionTypeKey] as? UInt
            if kind == AVAudioSession.InterruptionType.began.rawValue { return }
            MainActor.assumeIsolated { if let self { act(self) } }
        }
    }

    /// The text of the game, `thaw 144`: a name and a length in seconds. Empty: no music. Called with every frame.
    func play(_ text: String) {
        named = text
        settle()
    }

    /// Something more important sounds for so many seconds.
    func stepBack(_ seconds: Double) {
        until = CACurrentMediaTime() + seconds
        if playing != nil { fade() }
    }

    /// Something has changed around the game: what is silent now may be heard again, or the other way round.
    private func wake() {
        guard UIApplication.shared.applicationState != .background else { return }
        // Only an active session is told of the music of others.
        try? AVAudioSession.sharedInstance().setActive(true)
        others = AVAudioSession.sharedInstance().secondaryAudioShouldBeSilencedHint
        settle()
        if !engine.isRunning { begin() }
    }

    private func settle() {
        let text = others ? "" : named
        guard text != asked else { return }
        asked = text
        guard !text.isEmpty else { return leave(Self.off) }
        guard playing?.text != text else { return }
        Task {
            let wave = await Self.make(text)
            // Meanwhile another one may be asked for, or this one plays already.
            if let wave, asked == text, playing?.text != text { follow(text, wave) }
        }
    }

    /// All of it on one thread, for the samples belong to the thread that asks.
    @concurrent private nonisolated static func make(_ text: String) async -> sending AVAudioPCMBuffer? {
        let start = ContinuousClock.now
        let name = Array(text.prefix { $0 != " " }.utf8)
        game_text(name.count).update(from: name, count: name.count)
        let samples = game_song(), length = game_song_length()
        defer {
            // An empty name gives the room back: this thread lives on.
            _ = game_text(0)
            _ = game_song()
        }
        guard length > 0, let format = AVAudioFormat(standardFormatWithSampleRate: 32_000, channels: 2),
              let wave = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: AVAudioFrameCount(length / 2)),
              let sides = wave.floatChannelData else { return nil }
        wave.frameLength = wave.frameCapacity
        for at in 0..<length { sides[at % 2][at / 2] = Float(samples[at]) / 32_768 }
        Logger(subsystem: "co.dimm.krateron", category: "music")
            .notice("\(text, privacy: .public) made in \(start.duration(to: .now), privacy: .public)")
        return wave
    }

    private func follow(_ text: String, _ wave: AVAudioPCMBuffer) {
        leave(Self.over)
        let song = Song(text, wave)
        engine.attach(song.node)
        engine.connect(song.node, to: engine.mainMixerNode, format: wave.format)
        playing = song
        begin()
    }

    private func leave(_ seconds: Double) {
        guard let song = playing else { return }
        playing = nil
        leaving.append((song, seconds))
        fade()
    }

    /// From its start, also when the engine was stopped: its nodes may have lost what they had to play.
    private func begin() {
        guard let song = playing, UIApplication.shared.applicationState != .background else { return }
        if !engine.isRunning { try? engine.start() }
        // A node that plays without the engine ends the app.
        guard engine.isRunning else { return }
        song.strength = 0
        song.node.volume = 0
        song.node.stop()
        song.node.scheduleBuffer(song.wave, at: nil, options: .loops)
        song.node.play()
        fade()
    }

    /// Runs only while a strength changes.
    private func fade() {
        guard fading == nil else { return }
        fading = Task {
            var last = CACurrentMediaTime()
            repeat {
                try? await Task.sleep(for: .milliseconds(20))
                let now = CACurrentMediaTime()
                step(now, now - last)
                last = now
            } while !leaving.isEmpty || (playing.map { $0.strength < 1 || left < 1 } ?? false)
            // A song takes 37 MB, and is gone by now. Without any the engine rests.
            if playing == nil { engine.pause() }
            fading = nil
        }
    }

    private func step(_ now: Double, _ seconds: Double) {
        let way = 1 - Self.least
        left = now < until ? max(Self.least, left - way * seconds / Self.back) : min(1, left + way * seconds / Self.again)
        if let song = playing {
            song.strength = min(1, song.strength + seconds / Self.over)
            song.node.volume = Float(Self.loud * left * song.strength)
        }
        for (song, length) in leaving {
            song.strength -= seconds / length
            song.node.volume = Float(Self.loud * left * max(0, song.strength))
            if song.strength <= 0 {
                song.node.stop()
                engine.detach(song.node)
            }
        }
        leaving.removeAll { $0.song.strength <= 0 }
    }
}
