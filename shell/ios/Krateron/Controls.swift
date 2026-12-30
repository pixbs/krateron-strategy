import UIKit

/// The game once more in words, for VoiceOver: its controls as unseen buttons over the picture.
@MainActor
final class Controls: NSObject {
    private final class Control: UIAccessibilityElement {
        var line = 0
        var wake = {}

        // Always true: at false VoiceOver would touch the picture at this place instead.
        override func accessibilityActivate() -> Bool {
            if !accessibilityTraits.contains(.notEnabled) {
                game_control(line)
                wake()
            }
            return true
        }
    }

    private unowned let view: UIView
    private let wake: () -> Void
    private var text = ""
    private var controls: [Control] = []
    private var said: [Substring] = []

    init(_ view: UIView, wake: @escaping () -> Void) {
        self.view = view
        self.wake = wake
    }

    /// The controls of this moment. What stays in its place keeps its element, so VoiceOver stays on it.
    func read() -> [UIAccessibilityElement] {
        text = Krateron.read(game_controls())
        let size = CGFloat(game_scale()) / view.traitCollection.displayScale
        var before = controls
        controls = text.split(separator: "\n").enumerated().map { at, line in
            let words = line.split(separator: " ", maxSplits: 6)
            let numbers = words[..<4].map { CGFloat(Int($0) ?? 0) * size }
            let place = CGRect(x: numbers[0], y: numbers[1], width: numbers[2], height: numbers[3])
            let same = before.firstIndex { $0.accessibilityFrameInContainerSpace == place }
            let control = same.map { before.remove(at: $0) } ?? Control(accessibilityContainer: view)
            control.line = at
            control.wake = wake
            control.accessibilityFrameInContainerSpace = place
            control.accessibilityTraits =
                switch words[4] {
                case "0": [.button, .notEnabled]
                case "2": .link
                default: .button
                }
            control.accessibilityLanguage = String(words[5])
            control.accessibilityLabel = String(words[6])
            return control
        }
        return controls
    }

    /// After each frame. A line that is another one than before is read out.
    func update() {
        guard UIAccessibility.isVoiceOverRunning || UIAccessibility.isSwitchControlRunning else { return }
        let before = text
        _ = read()
        if text != before {
            // Once, when the planet has come to rest.
            NSObject.cancelPreviousPerformRequests(withTarget: self)
            perform(#selector(tell), with: nil, afterDelay: 0.1)
        }
        let lines = Krateron.read(game_said()).split(separator: "\n", omittingEmptySubsequences: false)
        let news = lines.enumerated().filter { at, line in
            !line.isEmpty && (at >= said.count || line != said[at])
        }
        said = lines
        if news.isEmpty { return }
        // In the queue, or the name of the pressed control would cut it off.
        // The language of the game may be another one than that of the phone.
        let language = Krateron.read(game_about()).prefix { $0 != "\n" }
        let words = NSAttributedString(
            string: news.map { String($0.element) }.joined(separator: ". "),
            attributes: [
                .accessibilitySpeechQueueAnnouncement: true, .accessibilitySpeechLanguage: String(language),
            ])
        UIAccessibility.post(notification: .announcement, argument: words)
    }

    @objc private func tell() {
        UIAccessibility.post(notification: .layoutChanged, argument: nil)
    }
}
