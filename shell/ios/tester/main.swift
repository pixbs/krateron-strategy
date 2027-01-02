// Who counts as a tester, for each answer the App Store can give. phones.yml builds it with Tester.swift and runs it.
import StoreKit

let answers: [(String, VerificationResult<AppStore.Environment>?, Bool)] = [
    ("sandbox", .verified(.sandbox), true),
    ("production", .verified(.production), false),
    ("xcode", .verified(.xcode), false),
    ("sandbox, not verified", .unverified(.sandbox, .invalidSignature), false),
    ("no answer", nil, false),
]
for (name, answer, wanted) in answers {
    let counts = Tester.counts(answer) { $0 }
    print("\(name): \(counts ? "a tester" : "nobody")")
    precondition(counts == wanted, name)
}
