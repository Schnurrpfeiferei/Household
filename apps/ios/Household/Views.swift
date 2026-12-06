import SwiftUI

struct RootView: View {
    @EnvironmentObject private var store: HouseholdStore

    var body: some View {
        Group {
            if let snapshot = store.snapshot {
                Group {
                    // An invite shows instead of the app, along with the
                    // sign-in form while nobody is signed in.
                    if let join = snapshot.join, join.step != .signIn {
                        JoinScreen(join: join, error: snapshot.error)
                    } else {
                        switch snapshot.connection {
                        case .loggedOut, .signingIn:
                            LoginView(snapshot: snapshot)
                        default:
                            if snapshot.awaitingProfile {
                                AwaitingScreen(error: snapshot.error)
                            } else if let onboarding = snapshot.onboarding, let profile = snapshot.profile {
                                WizardScreen(onboarding: onboarding, profile: profile, error: snapshot.error)
                            } else {
                                ShellView(snapshot: snapshot)
                            }
                        }
                    }
                }
                // `nil` follows the device.
                .preferredColorScheme(colorScheme(snapshot.appearance))
            } else if let error = store.startError {
                // The core did not start, so this is its technical reason.
                Text(verbatim: error)
                    .padding()
            }
        }
        .font(Kiesel.TextStyle.body)
        .foregroundStyle(Kiesel.ink)
        .tint(Kiesel.focus)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(Kiesel.paper.ignoresSafeArea())
    }

    private func colorScheme(_ appearance: Appearance) -> ColorScheme? {
        switch appearance {
        case .system: nil
        case .light: .light
        case .dark: .dark
        }
    }
}

private struct LoginView: View {
    @EnvironmentObject private var store: HouseholdStore
    let snapshot: HouseholdSnapshot
    @State private var email = ""
    // Kept only while the form is on screen, never saved.
    @State private var password = ""
    @State private var registering = false

    var body: some View {
        // Scrolls, because an invite above the form may not fit.
        GeometryReader { space in
            ScrollView {
                form.frame(maxWidth: .infinity, minHeight: space.size.height)
            }
        }
    }

    private var form: some View {
        let busy = snapshot.connection == .signingIn
        return KCard {
            Text(store.t("app-name")).font(Kiesel.TextStyle.title)
            if let join = snapshot.join {
                Invitation(join: join)
                Button(join.dismissLabel) { store.send(.dismissInvite) }
                    .buttonStyle(KButtonStyle(kind: .quiet, small: true))
            }
            KField(label: store.t("login-email"), text: $email)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
                .keyboardType(.emailAddress)
                .textContentType(.username)
                .submitLabel(.next)
            KField(label: store.t("login-password"), text: $password, secret: true)
                .textContentType(registering ? .newPassword : .password)
                .submitLabel(.go)
                .onSubmit(signIn)
            if registering {
                Text(store.t("login-password-hint") + " " + store.t("login-first-account")).metaStyle()
            }
            Button(store.t(busy ? (registering ? "login-creating" : "login-signing-in") : (registering ? "login-register" : "login-sign-in")), action: signIn)
                .buttonStyle(KButtonStyle(fill: true))
                .disabled(busy)
            Button(store.t(registering ? "login-to-sign-in" : "login-to-register")) { registering.toggle() }
                .buttonStyle(KButtonStyle(kind: .quiet, fill: true))
            ErrorLine(error: snapshot.error)
        }
        .frame(maxWidth: 352)
        .padding(Kiesel.Size.gutter)
        .onAppear { email = snapshot.lastEmail }
    }

    private func signIn() {
        store.send(registering ? .register(email: email, password: password) : .login(email: email, password: password))
    }
}

/// An area with its icon and the catalog key of its name.
private struct Area: Identifiable {
    let to: Destination
    let icon: String
    let key: String
    var id: String { key }
}

private let areas = [
    Area(to: .today, icon: "today", key: "area-today"),
    Area(to: .kitchen, icon: "kitchen", key: "area-kitchen"),
    Area(to: .money, icon: "money", key: "area-money"),
    Area(to: .home, icon: "home", key: "area-home"),
]

/// The catalog key of a screen's title.
private func title(_ destination: Destination) -> String {
    switch destination {
    case .today: "area-today"
    case .kitchen: "area-kitchen"
    case .money: "area-money"
    case .home: "area-home"
    case .settings: "screen-settings"
    case .profile: "screen-profile"
    case .appearance: "screen-appearance"
    case .household: "screen-household"
    case .about: "screen-about"
    }
}

/// What the settings menu says about a category: the catalog key of its note.
private func settingsNote(_ destination: Destination) -> String? {
    switch destination {
    case .profile: "settings-profile-note"
    case .appearance: "settings-appearance-note"
    case .household: "settings-households-note"
    case .about: "settings-about-note"
    default: nil
    }
}

/// On a phone the four areas float over the screen in an island, on anything
/// wider a sidebar sits beside it. A second island with the page's search and
/// add is for pages that have something to search or add; this app has none yet.
private struct ShellView: View {
    @EnvironmentObject private var store: HouseholdStore
    let snapshot: HouseholdSnapshot

    var body: some View {
        GeometryReader { space in
            if space.size.width < Kiesel.Size.tabletFrom {
                ZStack(alignment: .bottomLeading) {
                    ScreenView(snapshot: snapshot, phone: true)
                    areaIsland
                        .padding(.leading, Kiesel.Space.s3)
                        .padding(.bottom, Kiesel.Space.s4)
                }
            } else {
                HStack(spacing: 0) {
                    sidebar
                    ScreenView(snapshot: snapshot, phone: false)
                }
            }
        }
    }

    private var areaIsland: some View {
        HStack(spacing: Kiesel.Space.s1) {
            ForEach(areas) { area in
                let selected = area.to == snapshot.destination
                Button {
                    store.send(.navigate(to: area.to))
                } label: {
                    KIcon(name: area.icon)
                        .foregroundStyle(selected ? Kiesel.onInverse : Kiesel.inkSoft)
                        .frame(width: Kiesel.Size.control, height: Kiesel.Size.control)
                        .background(selected ? Kiesel.inverse : Color.clear, in: Circle())
                        .contentShape(Circle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel(store.t(area.key))
                .accessibilityAddTraits(selected ? .isSelected : [])
            }
        }
        .padding(Kiesel.Space.s2)
        .background(Kiesel.surface, in: Capsule())
        .overlay(Capsule().stroke(Kiesel.line, lineWidth: 1))
        .shadow(color: .black.opacity(0.12), radius: 6, y: 2)
    }

    private var sidebar: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Kiesel.Space.s1) {
                Text(store.t("app-name"))
                    .font(Kiesel.TextStyle.item)
                    .padding(.horizontal, Kiesel.Space.s3)
                    .padding(.bottom, Kiesel.Space.s4)
                ForEach(areas) { entry($0) }
            }
            .padding(.horizontal, Kiesel.Space.s3)
            .padding(.vertical, Kiesel.Space.s4)
        }
        .frame(width: Kiesel.Size.sidebar)
        .background(Kiesel.sunken.ignoresSafeArea())
    }

    private func entry(_ area: Area) -> some View {
        let selected = area.to == snapshot.destination
        return Button {
            store.send(.navigate(to: area.to))
        } label: {
            HStack(spacing: Kiesel.Space.s3) {
                KIcon(name: area.icon)
                Text(store.t(area.key)).font(Kiesel.TextStyle.label)
                Spacer()
            }
            .foregroundStyle(selected ? Kiesel.ink : Kiesel.inkSoft)
            .padding(.horizontal, Kiesel.Space.s3)
            .frame(minHeight: Kiesel.Size.control)
            .background(selected ? Kiesel.surface : Color.clear, in: Capsule())
            .contentShape(Capsule())
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(selected ? .isSelected : [])
    }
}

private struct ScreenView: View {
    @EnvironmentObject private var store: HouseholdStore
    let snapshot: HouseholdSnapshot
    let phone: Bool

    var body: some View {
        // A new identity per screen, so each opens at its top.
        ScrollView { column }
            .id(title(snapshot.destination))
        .frame(maxWidth: .infinity)
    }

    private var column: some View {
        VStack(alignment: .leading, spacing: Kiesel.Space.s4) {
            header
            ErrorLine(error: snapshot.error)
            if let spaces = snapshot.spaces {
                SpaceNotice(spaces: spaces)
            }
            screen
        }
        .padding(Kiesel.Size.gutter)
        // Clears the island that floats over the bottom of a phone.
        .padding(.bottom, phone ? Kiesel.Size.control + Kiesel.Space.s7 : 0)
        .frame(maxWidth: Kiesel.Size.column)
    }


    private var header: some View {
        let destination = snapshot.destination
        let isArea = areas.contains { $0.to == destination }
        return HStack(spacing: Kiesel.Space.s3) {
            // A Home page has a way back to the overview.
            if destination == .home, snapshot.homeSection != nil {
                KIconButton(icon: "back", label: store.t("action-back-to-home")) {
                    store.send(.openHomeSection(section: nil))
                }
            }
            // A settings category has a way back to the menu.
            if snapshot.settingsMenu.contains(destination) {
                KIconButton(icon: "back", label: store.t("action-back-to-settings")) {
                    store.send(.navigate(to: .settings))
                }
            }
            Text(store.t(destination == .home && snapshot.homeSection != nil ? "home-section-inventory" : title(destination)))
                .font(isArea
                    ? (phone ? Kiesel.TextStyle.displayPhone : Kiesel.TextStyle.display)
                    : Kiesel.TextStyle.title)
                .frame(maxWidth: .infinity, alignment: .leading)
                .accessibilityAddTraits(.isHeader)
            if let spaces = snapshot.spaces {
                SpaceSwitcher(spaces: spaces)
            }
            KIconButton(icon: "settings", label: store.t("screen-settings")) {
                store.send(.navigate(to: .settings))
            }
        }
    }

    @ViewBuilder
    private var screen: some View {
        switch snapshot.destination {
        case .today:
            empty("today-empty-title", "today-empty-note")
        case .kitchen:
            empty("kitchen-empty-title", "kitchen-empty-note")
        case .money:
            empty("money-empty-title", "money-empty-note")
        case .home:
            HomePage(snapshot: snapshot)
        case .settings:
            SettingsMenu(entries: snapshot.settingsMenu)
        case .profile:
            if let profile = snapshot.profile {
                ProfilePage(
                    profile: profile,
                    info: snapshot.info,
                    passwordInfo: snapshot.passwordInfo,
                    changingPassword: snapshot.changingPassword
                )
            } else {
                Text(store.t("profile-loading")).metaStyle()
            }
        case .appearance:
            AppearancePage(appearance: snapshot.appearance)
        case .about:
            AboutPage()
        case .household:
            if let spaces = snapshot.spaces {
                HouseholdPage(spaces: spaces)
            }
        }
    }

    /// An empty screen, from the catalog keys of its two lines.
    private func empty(_ headline: String, _ detail: String) -> some View {
        KCard(flat: true) {
            Text(store.t(headline)).font(Kiesel.TextStyle.item)
            Text(store.t(detail)).noteStyle()
        }
    }
}

/// One button per settings category, with its note.
private struct SettingsMenu: View {
    @EnvironmentObject private var store: HouseholdStore
    let entries: [Destination]

    var body: some View {
        ForEach(entries, id: \.self) { to in
            KCard {
                Button(store.t(title(to))) { store.send(.navigate(to: to)) }
                    .buttonStyle(KButtonStyle(kind: .outline))
                if let note = settingsNote(to) { Text(store.t(note)).metaStyle() }
            }
        }
    }
}

/// How the app looks on this device.
private struct AppearancePage: View {
    @EnvironmentObject private var store: HouseholdStore
    let appearance: Appearance

    private let choices: [(Appearance, String)] = [
        (.system, "appearance-system"), (.light, "appearance-light"), (.dark, "appearance-dark"),
    ]

    var body: some View {
        KCard {
            Text(store.t("settings-appearance")).font(Kiesel.TextStyle.label)
            KTrack {
                ForEach(choices, id: \.1) { item in
                    KChoice(
                        selected: appearance == item.0,
                        action: { store.send(.setAppearance(appearance: item.0)) }
                    ) {
                        Text(store.t(item.1))
                            .font(Kiesel.TextStyle.label)
                            .padding(.horizontal, Kiesel.Space.s4)
                    }
                }
            }
            Text(store.t("settings-saved-on-device")).metaStyle()
        }
    }
}

/// The font licences.
private struct AboutPage: View {
    @EnvironmentObject private var store: HouseholdStore
    @State private var showLicences = false

    var body: some View {
        KCard {
            Button(store.t(showLicences ? "settings-hide-font-licences" : "settings-font-licences")) {
                showLicences.toggle()
            }
            .buttonStyle(KButtonStyle(kind: .outline))
        }
        if showLicences {
            ForEach(["newsreader-OFL", "figtree-OFL"], id: \.self) { file in
                Text(licence(file)).metaStyle()
            }
        }
    }

    private func licence(_ file: String) -> String {
        guard let url = Bundle.main.url(forResource: file, withExtension: "txt"),
              let text = try? String(contentsOf: url, encoding: .utf8)
        else { return store.t("licence-missing", ["file": .text(text: file)]) }
        return text
    }
}

struct ErrorLine: View {
    @EnvironmentObject private var store: HouseholdStore
    let error: String?

    var body: some View {
        if let error {
            HStack {
                KIcon(name: "warn").foregroundStyle(Kiesel.danger)
                Text(error).font(Kiesel.TextStyle.label).foregroundStyle(Kiesel.danger)
                Spacer()
                Button(store.t("action-dismiss")) { store.send(.dismissError) }
                    .buttonStyle(KButtonStyle(kind: .quiet, small: true))
            }
        }
    }
}
