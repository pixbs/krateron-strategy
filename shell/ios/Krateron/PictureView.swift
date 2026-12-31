import UIKit

/// Shows the picture of the game, hands touches in, and lets the game sleep until it wants the next frame.
final class PictureView: UIView {
    /// nil in a scene.
    var games: Games?
    /// Another app has the screen.
    var isBehind = false { didSet { rest() } }
    private let picture = CALayer()
    private let sounds = Sounds()
    private let keep: (String) -> Void
    private var last = 0.0
    private lazy var controls = Controls(self) { [unowned self] in wake() }
    private lazy var link = CADisplayLink(target: self, selector: #selector(step))

    init(keep: @escaping (String) -> Void) {
        self.keep = keep
        super.init(frame: .zero)
        backgroundColor = UIColor(named: "Glacier")
        isMultipleTouchEnabled = true
        picture.magnificationFilter = .nearest
        picture.anchorPoint = .zero
        layer.addSublayer(picture)
        link.add(to: .main, forMode: .common)
        NotificationCenter.default.addObserver(
            self, selector: #selector(calm), name: UIAccessibility.reduceMotionStatusDidChangeNotification, object: nil)
        calm()
    }

    required init?(coder: NSCoder) { nil }

    override var accessibilityElements: [Any]? {
        get { controls.read() }
        set {}
    }

    @objc func wake() {
        NSObject.cancelPreviousPerformRequests(withTarget: self, selector: #selector(wake), object: nil)
        link.isPaused = false
    }

    /// The game rests behind another app, and behind the screens of Game Center.
    func rest() {
        game_away(isBehind || games?.isOpen == true)
        wake()
    }

    func end() {
        NSObject.cancelPreviousPerformRequests(withTarget: self)
        link.invalidate()
    }

    @objc private func calm() {
        game_still(UIAccessibility.isReduceMotionEnabled)
        wake()
    }

    @objc private func step() {
        link.isPaused = true
        guard !bounds.isEmpty else { return }  // measure() wakes the game as soon as there is a size
        let seconds = min(0.1, link.timestamp - last)
        last = link.timestamp
        game_time(Date().timeIntervalSince1970)
        if game_frame(seconds) { take() }
        let saved = read(game_save())
        if !saved.isEmpty { keep(saved) }
        sounds.play(read(game_sounds()).split(separator: "\n"))
        sounds.music.play(games?.isOpen == true ? "" : read(game_music()))
        let tap = Int(game_tap())
        if tap > 0 {
            let styles: [UIImpactFeedbackGenerator.FeedbackStyle] = [.light, .medium, .heavy]
            UIImpactFeedbackGenerator(style: styles[tap - 1]).impactOccurred()
        }
        games?.hear(read(game_asks()), read(game_achieved()))
        if let address = URL(string: read(game_link())) { UIApplication.shared.open(address) }
        controls.update()
        let next = game_next()
        if next == 0 { wake() } else if next > 0 { perform(#selector(wake), with: nil, afterDelay: next) }
    }

    private func take() {
        let width = game_picture_width(), height = game_picture_height()
        let bytes = Data(bytes: game_picture(), count: width * height * 4)
        let size = CGFloat(game_scale()) / traitCollection.displayScale
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        picture.bounds.size = CGSize(width: CGFloat(width) * size, height: CGFloat(height) * size)
        picture.contents = CGImage(
            width: width, height: height, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: width * 4,
            space: CGColorSpace(name: CGColorSpace.sRGB)!,
            bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.noneSkipLast.rawValue),
            provider: CGDataProvider(data: bytes as CFData)!, decode: nil, shouldInterpolate: false,
            intent: .defaultIntent)
        CATransaction.commit()
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        measure()
    }

    override func safeAreaInsetsDidChange() {
        super.safeAreaInsetsDidChange()
        measure()
    }

    private func measure() {
        guard !bounds.isEmpty else { return }
        let scale = traitCollection.displayScale, covered = safeAreaInsets
        game_screen(
            UInt32((bounds.width * scale).rounded()), UInt32((bounds.height * scale).rounded()), Float(scale),
            Float(covered.top), Float(covered.right), Float(covered.bottom), Float(covered.left))
        wake()
    }

    private func hand(_ kind: Int32, _ touches: Set<UITouch>) {
        let scale = traitCollection.displayScale
        for touch in touches {
            // A touch is the same object until it ends, so its address tells fingers apart.
            let id = UInt32(truncatingIfNeeded: Int(bitPattern: ObjectIdentifier(touch)))
            let place = touch.location(in: self)
            game_pointer(kind, id, Float(place.x * scale), Float(place.y * scale))
        }
        wake()
    }

    override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent?) { hand(0, touches) }
    override func touchesMoved(_ touches: Set<UITouch>, with event: UIEvent?) { hand(1, touches) }
    override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent?) { hand(2, touches) }
    override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent?) { hand(3, touches) }
}

/// The text that the game just handed over.
func read(_ text: UnsafePointer<UInt8>) -> String {
    String(decoding: UnsafeBufferPointer(start: text, count: game_text_length()), as: UTF8.self)
}
