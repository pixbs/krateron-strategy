import OSLog
import StoreKit

/// Whether this copy of the app came from TestFlight. There is one build for everybody: only the App Store knows where it
/// went, and apps from TestFlight always run in its sandbox.
enum Tester {
    /// It may take a while and need the net. `shared` opens no window, only `refresh()` asks to sign in.
    static func plays() async -> Bool {
        let isTester = counts(try? await AppTransaction.shared) { $0.environment }
        Logger(subsystem: "co.dimm.krateron", category: "tester")
            .notice("\(isTester ? "a tester plays" : "no tester plays", privacy: .public)")
        return isTester
    }

    /// nil: an error, so there is no answer.
    static func counts<App>(_ answer: VerificationResult<App>?, _ environment: (App) -> AppStore.Environment) -> Bool {
        guard case .verified(let app) = answer else { return false }
        return environment(app) == .sandbox
    }
}
