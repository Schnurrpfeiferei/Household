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
    case .components: "screen-components"
    case .household: "screen-household"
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
                Spacer().frame(height: Kiesel.Space.s5)

                entry(Area(to: .profile, icon: "profile", key: "screen-profile"))
                entry(Area(to: .settings, icon: "settings", key: "screen-settings"))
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
            if destination == .components {
                KIconButton(icon: "back", label: store.t("action-back-to-settings")) {
                    store.send(.navigate(to: .settings))
                }
            }
            Text(store.t(title(destination)))
                .font(isArea
                    ? (phone ? Kiesel.TextStyle.displayPhone : Kiesel.TextStyle.display)
                    : Kiesel.TextStyle.title)
                .frame(maxWidth: .infinity, alignment: .leading)
                .accessibilityAddTraits(.isHeader)
            if let spaces = snapshot.spaces {
                SpaceSwitcher(spaces: spaces)
            }
            if phone {
                KIconButton(icon: "profile", label: store.t("screen-profile")) {
                    store.send(.navigate(to: .profile))
                }
                KIconButton(icon: "settings", label: store.t("screen-settings")) {
                    store.send(.navigate(to: .settings))
                }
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
            empty("home-empty-title", "home-empty-note")
        case .settings:
            SettingsView(
                appearance: snapshot.appearance,
                info: snapshot.info,
                changingPassword: snapshot.changingPassword
            )
        case .profile:
            if let profile = snapshot.profile {
                ProfilePage(profile: profile, info: snapshot.info)
            } else {
                Text(store.t("profile-loading")).metaStyle()
            }
        case .components:
            GalleryView()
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

private struct SettingsView: View {
    @EnvironmentObject private var store: HouseholdStore
    let appearance: Appearance
    let info: String?
    let changingPassword: Bool
    @State private var showLicences = false
    @State private var currentPassword = ""
    @State private var newPassword = ""

    private let choices: [(Appearance, String)] = [
        (.system, "appearance-system"), (.light, "appearance-light"), (.dark, "appearance-dark"),
    ]

    var body: some View {
        KCard {
            Text(store.t("screen-household")).font(Kiesel.TextStyle.label)
            Text(store.t("settings-households-note")).metaStyle()
            Button(store.t("settings-households-open")) { store.send(.navigate(to: .household)) }
                .buttonStyle(KButtonStyle(kind: .outline))
        }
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
        KCard {
            Text(store.t("settings-password")).font(Kiesel.TextStyle.label)
            KField(label: store.t("settings-current-password"), text: $currentPassword, secret: true)
                .textContentType(.password)
            KField(label: store.t("settings-new-password"), text: $newPassword, secret: true)
                .textContentType(.newPassword)
            Text(store.t("login-password-hint")).metaStyle()
            Button(store.t(changingPassword ? "settings-changing-password" : "settings-change-password")) {
                store.send(.changePassword(currentPassword: currentPassword, newPassword: newPassword))
            }
            .buttonStyle(KButtonStyle(fill: true))
            .disabled(changingPassword)
            if let info { Text(info).metaStyle() }
        }
        .onChange(of: info) { _, new in if new != nil { currentPassword = ""; newPassword = "" } }
        KCard {
            Text(store.t("settings-more")).font(Kiesel.TextStyle.label)
            Flow {
                Button(store.t("screen-components")) { store.send(.navigate(to: .components)) }
                    .buttonStyle(KButtonStyle(kind: .outline))
                Button(store.t(showLicences ? "settings-hide-font-licences" : "settings-font-licences")) {
                    showLicences.toggle()
                }
                .buttonStyle(KButtonStyle(kind: .outline))
                Button(store.t("settings-sign-out")) { store.send(.logout) }
                    .buttonStyle(KButtonStyle(kind: .quiet))
            }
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
