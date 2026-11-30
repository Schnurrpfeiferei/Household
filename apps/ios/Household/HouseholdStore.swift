import Foundation

/// Owns the Rust core and republishes its snapshots on the main thread.
///
/// The types without a declaration here (`MobileApp`, `HouseholdSnapshot`, ...) are
/// the UniFFI bindings in `Generated/swift`.
final class HouseholdStore: ObservableObject {
    @Published private(set) var snapshot: HouseholdSnapshot?
    @Published private(set) var startError: String?

    private var core: MobileApp?

    init() {
        let server = Bundle.main.object(forInfoDictionaryKey: "HouseholdServer") as? String
        do {
            let directory = try FileManager.default.url(
                for: .applicationSupportDirectory,
                in: .userDomainMask,
                appropriateFor: nil,
                create: true
            )
            let core = try MobileApp(
                serverUrl: server ?? "http://127.0.0.1:8080",
                dataDir: directory.path,
                secureStore: KeychainStore()
            )
            self.core = core
            snapshot = core.snapshot()
            core.subscribe(observer: Observer(store: self))
            core.dispatch(event: .start)
        } catch {
            startError = String(describing: error)
        }
    }

    func send(_ event: HouseholdEvent) {
        core?.dispatch(event: event)
    }

    private final class Observer: HouseholdObserver, @unchecked Sendable {
        private weak var store: HouseholdStore?

        init(store: HouseholdStore) {
            self.store = store
        }

        // Called on a core thread. The main queue preserves the order.
        func changed(snapshot: HouseholdSnapshot) {
            DispatchQueue.main.async { [weak store] in
                store?.snapshot = snapshot
            }
        }
    }
}
