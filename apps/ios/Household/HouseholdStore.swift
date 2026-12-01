import Foundation

/// Owns the Rust core and republishes its snapshots on the main thread.
///
/// The types without a declaration here (`MobileApp`, `HouseholdSnapshot`, ...) are
/// the UniFFI bindings in `Generated/swift`.
final class HouseholdStore: ObservableObject {
    @Published private(set) var snapshot: HouseholdSnapshot?
    @Published private(set) var startError: String?
    /// The snapshot's language. Every visible text comes from here.
    @Published private(set) var texts = Texts(language: .en, formatLocale: "en-US")
    /// The locale `texts` writes numbers and dates for.
    private var formatLocale = "en-US"

    private var core: MobileApp?
    private var localeObserver: NSObjectProtocol?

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
            // Before the first snapshot, so that it is already in the right language.
            core.dispatch(event: .deviceLanguages(languages: Locale.preferredLanguages))
            core.dispatch(event: HouseholdStore.deviceRegion())
            localeObserver = NotificationCenter.default.addObserver(
                forName: NSLocale.currentLocaleDidChangeNotification,
                object: nil,
                queue: .main
            ) { [weak self] _ in
                self?.send(.deviceLanguages(languages: Locale.preferredLanguages))
                self?.send(HouseholdStore.deviceRegion())
            }
            apply(core.snapshot())
            core.subscribe(observer: Observer(store: self))
            core.dispatch(event: .start)
        } catch {
            startError = String(describing: error)
        }
    }

    deinit {
        if let localeObserver {
            NotificationCenter.default.removeObserver(localeObserver)
        }
    }

    func send(_ event: HouseholdEvent) {
        core?.dispatch(event: event)
    }

    /// How this device writes dates and numbers, and its distance from UTC.
    static func deviceRegion() -> HouseholdEvent {
        .deviceRegion(
            locale: Locale.current.identifier(.bcp47),
            utcOffsetMinutes: Int32(TimeZone.current.secondsFromGMT() / 60)
        )
    }

    /// The profile picture file, if the core holds one.
    func picture() -> Data? {
        core?.picture()
    }

    /// The app's language, for the system's own controls.
    var locale: Locale {
        Locale(identifier: "\(texts.language())")
    }

    /// A field's label, marked as optional.
    func optional(_ key: String) -> String {
        t("profile-optional", ["label": .text(text: t(key))])
    }

    /// The text for a catalog key, in English if the language lacks it.
    func t(_ key: String) -> String {
        texts.get(key: key)
    }

    /// A text with placeholders; numbers are written for the language.
    func t(_ key: String, _ args: [String: TextValue]) -> String {
        texts.format(key: key, args: args.map { TextArg(name: $0.key, value: $0.value) })
    }

    fileprivate func apply(_ snapshot: HouseholdSnapshot) {
        if snapshot.language != texts.language() || snapshot.formatLocale != formatLocale {
            formatLocale = snapshot.formatLocale
            texts = Texts(language: snapshot.language, formatLocale: formatLocale)
        }
        self.snapshot = snapshot
    }

    private final class Observer: HouseholdObserver, @unchecked Sendable {
        private weak var store: HouseholdStore?

        init(store: HouseholdStore) {
            self.store = store
        }

        // Called on a core thread. The main queue preserves the order.
        func changed(snapshot: HouseholdSnapshot) {
            DispatchQueue.main.async { [weak store] in
                store?.apply(snapshot)
            }
        }
    }
}
