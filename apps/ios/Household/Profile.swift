import PhotosUI
import SwiftUI

/// The longest side a converted photo needs.
private let longestSide: CGFloat = 1600

/// What is typed into the detail fields, until the saved details change.
private struct Drafts: Equatable {
    var handle = ""
    var firstName = ""
    var middleName = ""
    var surname = ""
    var birthday = ""

    init() {}

    init(_ profile: ProfileView) {
        handle = profile.handle
        firstName = profile.firstName
        middleName = profile.middleName
        surname = profile.surname
        birthday = profile.birthday
    }

    /// The fields of a wizard step, or all of them from the profile page.
    func save(_ step: OnboardingStep?) -> HouseholdEvent {
        .saveProfile(
            handle: step == nil || step == .handle ? handle : nil,
            firstName: step == nil || step == .name ? firstName : nil,
            middleName: step == nil || step == .name ? middleName : nil,
            surname: step == nil || step == .name ? surname : nil,
            birthday: step == nil || step == .birthday ? birthday : nil
        )
    }
}

private struct HandleField: View {
    @EnvironmentObject private var store: HouseholdStore
    let profile: ProfileView
    @Binding var drafts: Drafts
    let submit: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: Kiesel.Space.s2) {
            KField(label: store.t("profile-handle"), text: $drafts.handle, error: profile.errors.handle)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
                .keyboardType(.asciiCapable)
                .textContentType(.username)
                .onSubmit(submit)
            Text(store.t("profile-handle-hint")).metaStyle()
        }
    }
}

private struct NameFields: View {
    @EnvironmentObject private var store: HouseholdStore
    let profile: ProfileView
    @Binding var drafts: Drafts
    let submit: () -> Void

    var body: some View {
        KField(label: store.t("profile-first-name"), text: $drafts.firstName, error: profile.errors.firstName)
            .textContentType(.givenName)
            .onSubmit(submit)
        KField(label: store.optional("profile-middle-name"), text: $drafts.middleName, error: profile.errors.middleName)
            .textContentType(.middleName)
            .onSubmit(submit)
        KField(label: store.optional("profile-surname"), text: $drafts.surname, error: profile.errors.surname)
            .textContentType(.familyName)
            .onSubmit(submit)
    }
}

private struct ErrorText: View {
    let error: String

    var body: some View {
        HStack(spacing: Kiesel.Space.s2) {
            KIcon(name: "warn")
            Text(error).font(Kiesel.TextStyle.label)
        }
        .foregroundStyle(Kiesel.danger)
    }
}

/// The calendar the core's dates are in, without a time zone's shifts.
private let gregorian: Calendar = {
    var calendar = Calendar(identifier: .gregorian)
    calendar.timeZone = TimeZone(identifier: "UTC") ?? .current
    return calendar
}()

/// `YYYY-MM-DD` as a date, if it is one.
private func date(from text: String) -> Date? {
    let parts = text.split(separator: "-").compactMap { Int($0) }
    guard parts.count == 3 else { return nil }
    return gregorian.date(from: DateComponents(year: parts[0], month: parts[1], day: parts[2]))
}

private struct BirthdayField: View {
    @EnvironmentObject private var store: HouseholdStore
    let profile: ProfileView
    @Binding var drafts: Drafts
    @State private var choosing = false
    @State private var chosen = Date()

    var body: some View {
        let label = store.optional("profile-birthday")
        VStack(alignment: .leading, spacing: Kiesel.Space.s2) {
            Text(label).font(Kiesel.TextStyle.label)
            Button(shown ?? store.t("profile-choose-date")) {
                chosen = date(from: drafts.birthday) ?? Date()
                choosing = true
            }
            .buttonStyle(KButtonStyle(kind: .outline, fill: true))
            .accessibilityLabel("\(shown ?? store.t("profile-choose-date")), \(label)")
            if let error = profile.errors.birthday {
                ErrorText(error: error)
            }
        }
        .sheet(isPresented: $choosing) {
            VStack(spacing: Kiesel.Space.s4) {
                DatePicker(label, selection: $chosen, displayedComponents: .date)
                    .datePickerStyle(.wheel)
                    .labelsHidden()
                    .environment(\.calendar, gregorian)
                    .environment(\.timeZone, gregorian.timeZone)
                    .environment(\.locale, store.locale)
                HStack(spacing: Kiesel.Space.s3) {
                    Button(store.t("profile-cancel")) { choosing = false }
                        .buttonStyle(KButtonStyle(kind: .quiet, fill: true))
                    Button(store.t("profile-ok")) {
                        let parts = gregorian.dateComponents([.year, .month, .day], from: chosen)
                        drafts.birthday = String(
                            format: "%04d-%02d-%02d", parts.year ?? 0, parts.month ?? 0, parts.day ?? 0
                        )
                        choosing = false
                    }
                    .buttonStyle(KButtonStyle(fill: true))
                }
            }
            .padding(Kiesel.Size.gutter)
            .presentationDetents([.medium])
        }
    }

    private var shown: String? {
        guard let value = date(from: drafts.birthday) else { return nil }
        let parts = gregorian.dateComponents([.year, .month, .day], from: value)
        let day = CalendarDate(
            year: Int32(parts.year ?? 0),
            month: UInt8(parts.month ?? 0),
            day: UInt8(parts.day ?? 0)
        )
        return store.texts.date(date: day, length: .long)
    }
}

/// The bytes to upload: the photo if it is a kind the server takes, and
/// otherwise, such as for HEIF, a smaller JPEG copy.
private func upload(_ file: Data) -> Data? {
    let jpeg = file.starts(with: [0xff, 0xd8, 0xff])
    let png = file.starts(with: [0x89, 0x50, 0x4e, 0x47])
    let webp = file.starts(with: Array("RIFF".utf8)) && file.dropFirst(8).starts(with: Array("WEBP".utf8))
    if jpeg || png || webp { return file }
    guard let image = UIImage(data: file) else { return nil }
    let scale = min(1, longestSide / max(image.size.width, image.size.height))
    let size = CGSize(width: image.size.width * scale, height: image.size.height * scale)
    let format = UIGraphicsImageRendererFormat()
    format.scale = 1
    return UIGraphicsImageRenderer(size: size, format: format)
        .jpegData(withCompressionQuality: 0.9) { _ in
            image.draw(in: CGRect(origin: .zero, size: size))
        }
}

/// The picture or the initials, and the buttons that change it.
private struct PictureBlock: View {
    @EnvironmentObject private var store: HouseholdStore
    let profile: ProfileView
    @State private var item: PhotosPickerItem?
    @State private var image: UIImage?
    @State private var unreadable = false

    var body: some View {
        let name = image == nil
            ? store.t("profile-your-initials", ["initials": .text(text: profile.initials)])
            : store.t("profile-your-photo")
        VStack(spacing: Kiesel.Space.s3) {
            ZStack {
                Circle().fill(Kiesel.homeWash)
                if let image {
                    Image(uiImage: image).resizable().scaledToFill()
                } else {
                    Text(profile.initials)
                        .font(Kiesel.TextStyle.display)
                        .foregroundStyle(Kiesel.home)
                }
            }
            .frame(width: 128, height: 128)
            .clipShape(Circle())
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(name)
            .accessibilityAddTraits(.isImage)
            Flow {
                PhotosPicker(selection: $item, matching: .images) {
                    Text(store.t(profile.hasPicture ? "profile-replace" : "profile-upload"))
                }
                .buttonStyle(KButtonStyle(kind: .outline, small: true))
                .disabled(profile.uploading)
                if profile.hasPicture && !profile.uploading {
                    Button(store.t("profile-remove-photo")) { store.send(.removePicture) }
                        .buttonStyle(KButtonStyle(kind: .quiet, small: true))
                }
            }
            Text(store.t("profile-picture-hint")).metaStyle()
            if profile.uploading {
                Text(store.t("profile-uploading")).metaStyle()
            }
            if let error = profile.errors.picture ?? (unreadable ? store.t("error-file-unreadable") : nil) {
                ErrorText(error: error)
            }
        }
        .frame(maxWidth: .infinity)
        .onChange(of: profile.pictureRevision, initial: true) { _, revision in
            image = revision == 0 ? nil : store.picture().flatMap { UIImage(data: $0) }
        }
        .onChange(of: item) { _, chosen in
            guard let chosen else { return }
            unreadable = false
            Task { @MainActor in
                let file = try? await chosen.loadTransferable(type: Data.self)
                if let file = file.flatMap(upload) {
                    store.send(.uploadPicture(file: file))
                } else {
                    unreadable = true
                }
                // So that choosing the same photo again is a change too.
                item = nil
            }
        }
    }
}

/// One language or region setting: its name, source and choices.
private struct SettingRow: View {
    @EnvironmentObject private var store: HouseholdStore
    let setting: RegionSetting
    let key: String
    let view: SettingView

    var body: some View {
        let label = store.t(key)
        VStack(alignment: .leading, spacing: Kiesel.Space.s2) {
            HStack(spacing: Kiesel.Space.s2) {
                Text(label).font(Kiesel.TextStyle.label)
                Spacer()
                if view.fromDevice {
                    Text(store.t("region-from-device")).metaStyle()
                } else {
                    Button(store.t("region-use-device")) {
                        store.send(.setRegion(setting: setting, value: nil))
                    }
                    .buttonStyle(KButtonStyle(kind: .quiet, small: true))
                }
            }
            if setting == .firstWeekday {
                KColumnTrack {
                    ForEach(view.options, id: \.value) { option in
                        KChoice(selected: view.selected == option.value, action: { choose(option.value) }) {
                            Text(option.label)
                                .font(Kiesel.TextStyle.label)
                                .padding(.horizontal, Kiesel.Space.s4)
                                .frame(maxWidth: .infinity)
                        }
                    }
                }
            } else {
                let current = view.options.first { $0.value == view.selected }?.label ?? view.selected
                Menu {
                    ForEach(view.options, id: \.value) { option in
                        Button {
                            choose(option.value)
                        } label: {
                            Text(option.label)
                            if option.value == view.selected {
                                Image(systemName: "checkmark")
                            }
                        }
                    }
                } label: {
                    Text(current)
                        .font(Kiesel.TextStyle.label)
                        .foregroundStyle(Kiesel.ink)
                        .padding(.horizontal, Kiesel.Space.s4)
                        .frame(maxWidth: .infinity, minHeight: Kiesel.Size.control)
                        .overlay(Capsule().strokeBorder(Kiesel.control, lineWidth: 1.5))
                        .contentShape(Capsule())
                }
                .accessibilityLabel("\(current), \(label)")
            }
        }
    }

    private func choose(_ value: String) {
        store.send(.setRegion(setting: setting, value: value))
    }
}

private struct RegionBlock: View {
    let profile: ProfileView

    var body: some View {
        let region = profile.region
        SettingRow(setting: .language, key: "region-language", view: region.language)
        SettingRow(setting: .format, key: "region-format", view: region.format)
        SettingRow(setting: .currency, key: "region-currency", view: region.currency)
        SettingRow(setting: .firstWeekday, key: "region-first-weekday", view: region.firstWeekday)
    }
}

struct ProfilePage: View {
    @EnvironmentObject private var store: HouseholdStore
    let profile: ProfileView
    let info: String?
    let passwordInfo: String?
    let changingPassword: Bool
    @State private var drafts = Drafts()
    @State private var currentPassword = ""
    @State private var newPassword = ""

    var body: some View {
        KCard {
            Text(store.t("profile-picture")).font(Kiesel.TextStyle.label)
            PictureBlock(profile: profile)
        }
        KCard {
            HandleField(profile: profile, drafts: $drafts, submit: submit)
            NameFields(profile: profile, drafts: $drafts, submit: submit)
            BirthdayField(profile: profile, drafts: $drafts)
            if !profile.birthday.isEmpty {
                Button(store.t("profile-remove-birthday")) {
                    store.send(.saveProfile(
                        handle: nil, firstName: nil, middleName: nil, surname: nil, birthday: ""
                    ))
                }
                .buttonStyle(KButtonStyle(kind: .quiet, small: true))
            }
            Button(store.t(profile.saving ? "profile-saving" : "profile-save"), action: submit)
                .buttonStyle(KButtonStyle(fill: true))
                .disabled(profile.saving)
            if let info { Text(info).metaStyle() }
        }
        .onChange(of: profile.revision, initial: true) { _, _ in drafts = Drafts(profile) }
        KCard {
            Text(store.t("profile-region")).font(Kiesel.TextStyle.label)
            RegionBlock(profile: profile)
            Text(store.t("profile-region-note")).metaStyle()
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
            if let passwordInfo { Text(passwordInfo).metaStyle() }
        }
        .onChange(of: passwordInfo) { _, new in if new != nil { currentPassword = ""; newPassword = "" } }
        Button(store.t("settings-sign-out")) { store.send(.logout) }
            .buttonStyle(KButtonStyle(kind: .quiet))
    }

    private func submit() {
        store.send(drafts.save(nil))
    }
}

/// Shown while it is not yet known whether the wizard is due.
struct AwaitingScreen: View {
    @EnvironmentObject private var store: HouseholdStore
    let error: String?

    var body: some View {
        KCard {
            Text(store.t("profile-loading")).font(Kiesel.TextStyle.title)
            ErrorLine(error: error)
            Button(store.t("settings-sign-out")) { store.send(.logout) }
                .buttonStyle(KButtonStyle(kind: .quiet))
        }
        .frame(maxWidth: 352)
        .padding(Kiesel.Size.gutter)
    }
}

struct WizardScreen: View {
    @EnvironmentObject private var store: HouseholdStore
    let onboarding: OnboardingView
    let profile: ProfileView
    let error: String?
    @State private var drafts = Drafts()

    var body: some View {
        GeometryReader { space in
            ScrollView {
                column
                    // The actions sit at the bottom while there is room.
                    .frame(maxWidth: 480, minHeight: space.size.height, alignment: .top)
                    .frame(maxWidth: .infinity)
            }
            // Each step opens scrolled to its top.
            .id(onboarding.step)
        }
        .onChange(of: profile.revision, initial: true) { _, _ in drafts = Drafts(profile) }
    }

    private var framed: Bool {
        onboarding.step == .welcome || onboarding.step == .done
    }

    private var busy: Bool {
        profile.saving || (onboarding.step == .picture && profile.uploading)
    }

    private var column: some View {
        VStack(alignment: .leading, spacing: Kiesel.Space.s4) {
            HStack(spacing: Kiesel.Space.s3) {
                if onboarding.number > 0 {
                    let label = store.t("onboarding-progress", [
                        "number": .number(number: Double(onboarding.number)),
                        "total": .number(number: Double(onboarding.total)),
                    ])
                    VStack(alignment: .leading, spacing: Kiesel.Space.s1) {
                        Text(label).metaStyle()
                        KMeter(
                            fraction: CGFloat(onboarding.number) / CGFloat(onboarding.total),
                            name: label,
                            area: Kiesel.inverse
                        )
                    }
                } else {
                    Spacer()
                }
                Button(store.t("settings-sign-out")) { store.send(.logout) }
                    .buttonStyle(KButtonStyle(kind: .quiet, small: true))
            }
            ErrorLine(error: error)
            if framed {
                Mascot(move: onboarding.step == .welcome ? .hello : .done)
                    .id(onboarding.step)
                    .frame(maxWidth: .infinity)
                    .padding(Kiesel.Space.s3)
                    .background(Kiesel.sunken, in: RoundedRectangle(cornerRadius: Kiesel.Radius.large))
            }
            Text(title)
                .font(framed ? Kiesel.TextStyle.displayPhone : Kiesel.TextStyle.title)
                .multilineTextAlignment(framed ? .center : .leading)
                .frame(maxWidth: .infinity, alignment: framed ? .center : .leading)
                .accessibilityAddTraits(.isHeader)
            Text(note)
                .noteStyle()
                .multilineTextAlignment(framed ? .center : .leading)
                .frame(maxWidth: .infinity, alignment: framed ? .center : .leading)
            fields
            Spacer(minLength: Kiesel.Space.s4)
            actions
        }
        .padding(Kiesel.Size.gutter)
    }

    @ViewBuilder
    private var fields: some View {
        switch onboarding.step {
        case .handle:
            HandleField(profile: profile, drafts: $drafts, submit: submit)
        case .name:
            NameFields(profile: profile, drafts: $drafts, submit: submit)
        case .region:
            RegionBlock(profile: profile)
        case .picture:
            PictureBlock(profile: profile)
        case .birthday:
            BirthdayField(profile: profile, drafts: $drafts)
        case .welcome, .done:
            EmptyView()
        }
    }

    private var actions: some View {
        HStack(spacing: Kiesel.Space.s2) {
            if !framed {
                Button(store.t("onboarding-back")) { store.send(.onboardingBack) }
                    .buttonStyle(KButtonStyle(kind: .quiet))
            }
            if onboarding.canSkip {
                Button(store.t("onboarding-skip")) { store.send(.onboardingSkip) }
                    .buttonStyle(KButtonStyle(kind: .outline))
            }
            Button(store.t(mainKey), action: submit)
                .buttonStyle(KButtonStyle(fill: true))
                .disabled(busy)
        }
    }

    private var mainKey: String {
        if busy { return "profile-saving" }
        switch onboarding.step {
        case .welcome: return "onboarding-start"
        case .done: return "onboarding-enter"
        default: return "onboarding-continue"
        }
    }

    private var title: String {
        switch onboarding.step {
        case .welcome: store.t("onboarding-welcome-title")
        case .handle: store.t("onboarding-handle-title")
        case .name: store.t("onboarding-name-title")
        case .region: store.t("profile-region")
        case .picture: store.t("onboarding-picture-title")
        case .birthday: store.t("onboarding-birthday-title")
        case .done: store.t("onboarding-done-title")
        }
    }

    private var note: String {
        switch onboarding.step {
        case .welcome: store.t("onboarding-welcome-note")
        case .handle: store.t("onboarding-handle-note")
        case .region: store.t("onboarding-region-note")
        case .picture: store.t("onboarding-picture-note")
        case .name, .birthday: store.t("onboarding-private-note")
        case .done: store.t("onboarding-done-note", ["handle": .text(text: profile.handle)])
        }
    }

    private func submit() {
        switch onboarding.step {
        case .handle, .name, .birthday: store.send(drafts.save(onboarding.step))
        default: store.send(.onboardingNext)
        }
    }
}
