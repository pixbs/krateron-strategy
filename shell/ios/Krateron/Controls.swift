import UIKit

/// The game once more in words, for VoiceOver: its controls as unseen buttons over the picture.
@MainActor
final class Controls: NSObject {
    private final class Control: UIAccessibilityElement {
        var press = {}

        // Always true: at false VoiceOver would touch the picture at this place instead.
        override func accessibilityActivate() -> Bool {
            if !accessibilityTraits.contains(.notEnabled) { press() }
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

    /// The controls of this moment. A line keeps its element, so VoiceOver keeps its place.
    func read() -> [UIAccessibilityElement] {
        text = Krateron.read(game_controls())
        let lines = text.split(separator: "\n")
        let size = CGFloat(game_scale()) / view.traitCollection.displayScale
        while controls.count < lines.count {
            let line = controls.count
            let control = Control(accessibilityContainer: view)
            control.press = { [wake] in
                game_control(line)
                wake()
            }
            controls.append(control)
        }
        controls.removeLast(controls.count - lines.count)
        for (control, line) in zip(controls, lines) {
            let words = line.split(separator: " ", maxSplits: 5)
            let place = words[..<4].map { CGFloat(Int($0) ?? 0) * size }
            control.accessibilityFrameInContainerSpace = CGRect(
                x: place[0], y: place[1], width: place[2], height: place[3])
            control.accessibilityTraits = words[4] == "1" ? .button : [.button, .notEnabled]
            control.accessibilityLabel = String(words[5])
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
        let words = NSAttributedString(
            string: news.map { String($0.element) }.joined(separator: ". "),
            attributes: [.accessibilitySpeechQueueAnnouncement: true])
        UIAccessibility.post(notification: .announcement, argument: words)
    }

    @objc private func tell() {
        UIAccessibility.post(notification: .layoutChanged, argument: nil)
    }
}
