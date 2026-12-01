import SwiftUI
import UIKit

/// The mascot, who the invite is from and what to do about it.
struct Invitation: View {
    let join: JoinView

    var body: some View {
        Mascot(move: .hello)
            .frame(maxWidth: .infinity)
            .padding(Kiesel.Space.s3)
            .background(Kiesel.sunken, in: RoundedRectangle(cornerRadius: Kiesel.Radius.large))
        Text(join.title)
            .font(Kiesel.TextStyle.title)
            .accessibilityAddTraits(.isHeader)
        Text(join.note).noteStyle()
    }
}

/// An opened household invite on a screen of its own.
struct JoinScreen: View {
    @EnvironmentObject private var store: HouseholdStore
    let join: JoinView
    let error: String?

    var body: some View {
        ScrollView {
            KCard {
                Invitation(join: join)
                if join.step == .offer || join.step == .joining {
                    let joining = join.step == .joining
                    Button(store.t(joining ? "join-joining" : "join-accept")) { store.send(.acceptInvite) }
                        .buttonStyle(KButtonStyle(fill: true))
                        .disabled(joining)
                }
                Button(join.dismissLabel) { store.send(.dismissInvite) }
                    .buttonStyle(KButtonStyle(kind: .quiet, fill: true))
                ErrorLine(error: error)
            }
            .frame(maxWidth: 352)
            .padding(Kiesel.Size.gutter)
            .frame(maxWidth: .infinity)
        }
    }
}

/// The latest news about a membership.
struct SpaceNotice: View {
    @EnvironmentObject private var store: HouseholdStore
    let spaces: SpacesView

    var body: some View {
        if let notice = spaces.notice {
            HStack(spacing: Kiesel.Space.s3) {
                Text(notice).font(Kiesel.TextStyle.label)
                Spacer()
                Button(store.t("action-dismiss")) { store.send(.dismissError) }
                    .buttonStyle(KButtonStyle(kind: .quiet, small: true))
            }
        }
    }
}

/// The people of a space as overlapping circles with their initials. They are
/// decoration: whatever holds them is named after the space.
private struct Avatars: View {
    let space: SpaceChoice

    private let tones: [(Color, Color)] = [
        (Kiesel.recipes, Kiesel.recipesWash),
        (Kiesel.cooking, Kiesel.cookingWash),
        (Kiesel.money, Kiesel.moneyWash),
        (Kiesel.home, Kiesel.homeWash),
    ]

    var body: some View {
        HStack(spacing: -8) {
            ForEach(Array(space.avatars.enumerated()), id: \.offset) { _, avatar in
                let tone = tones[Int(avatar.tone) % tones.count]
                circle(avatar.initials, ink: tone.0, wash: tone.1)
            }
            if space.more > 0 {
                circle("+\(space.more)", ink: Kiesel.inkSoft, wash: Kiesel.sunken)
            }
        }
        .accessibilityHidden(true)
    }

    private func circle(_ label: String, ink: Color, wash: Color) -> some View {
        Text(verbatim: label)
            .font(Kiesel.TextStyle.meta.weight(.bold))
            .foregroundStyle(ink)
            .frame(width: 32, height: 32)
            .background(wash, in: Circle())
            .overlay(Circle().strokeBorder(Kiesel.surface, lineWidth: 2))
    }
}

/// The current space as avatars; a tap opens the list of every space.
struct SpaceSwitcher: View {
    @EnvironmentObject private var store: HouseholdStore
    let spaces: SpacesView
    @State private var open = false

    var body: some View {
        Button { open = true } label: {
            if let current = spaces.spaces.first(where: { $0.selected }) {
                Avatars(space: current)
            }
        }
        .buttonStyle(.plain)
        .padding(.horizontal, Kiesel.Space.s3)
        .frame(minHeight: Kiesel.Size.control)
        .background(Kiesel.surface, in: Capsule())
        .lifted()
        .accessibilityLabel(store.t("space-current", ["name": .text(text: spaces.current)]))
        .popover(isPresented: $open) { list.presentationCompactAdaptation(.popover) }
    }

    private var list: some View {
        VStack(alignment: .leading, spacing: Kiesel.Space.s1) {
            ForEach(spaces.spaces, id: \.id) { space in
                Button {
                    open = false
                    store.send(.selectSpace(household: space.id))
                } label: {
                    HStack(spacing: Kiesel.Space.s3) {
                        Text(space.name).font(Kiesel.TextStyle.body)
                        Spacer(minLength: Kiesel.Space.s3)
                        Avatars(space: space)
                    }
                    .padding(.horizontal, Kiesel.Space.s3)
                    .frame(minHeight: Kiesel.Size.control)
                    .background(space.selected ? Kiesel.sunken : Color.clear, in: RoundedRectangle(cornerRadius: Kiesel.Radius.medium))
                    .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .accessibilityAddTraits(space.selected ? .isSelected : [])
            }
            Divider()
            Button {
                open = false
                store.send(.navigate(to: .household))
            } label: {
                HStack(spacing: Kiesel.Space.s3) {
                    KIcon(name: "plus", size: 16)
                    Text(store.t("space-new")).font(Kiesel.TextStyle.body)
                    Spacer()
                }
                .foregroundStyle(Kiesel.inkSoft)
                .padding(.horizontal, Kiesel.Space.s3)
                .frame(minHeight: Kiesel.Size.control)
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
        }
        .padding(Kiesel.Space.s2)
        .frame(minWidth: 256)
        .background(Kiesel.surface)
    }
}

struct HouseholdPage: View {
    @EnvironmentObject private var store: HouseholdStore
    let spaces: SpacesView
    @State private var name = ""
    @State private var link = ""

    var body: some View {
        if let household = spaces.household {
            MembersCard(household: household)
            if let confirm = household.confirm {
                ConfirmCard(confirm: confirm)
            }
            if let invites = household.invites {
                InvitesCard(invites: invites, link: household.shareLink)
            }
        }
        KCard {
            Text(store.t("household-create-title")).font(Kiesel.TextStyle.label)
            Text(store.t("household-create-note")).metaStyle()
            KField(label: store.t("household-name"), text: $name, error: spaces.nameError)
                .submitLabel(.done)
                .onSubmit(create)
            Button(store.t(spaces.creating ? "household-creating" : "household-create"), action: create)
                .buttonStyle(KButtonStyle(fill: true))
                .disabled(spaces.creating)
        }
        // Emptied when the core says so.
        .onChange(of: spaces.formRevision) { _, _ in
            name = ""
            link = ""
        }
        KCard {
            Text(store.t("household-link-title")).font(Kiesel.TextStyle.label)
            KField(label: store.t("household-link-label"), text: $link)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
                .keyboardType(.URL)
                .submitLabel(.go)
                .onSubmit(open)
            Button(store.t("household-link-open"), action: open)
                .buttonStyle(KButtonStyle(kind: .outline, fill: true))
        }
    }

    private func create() {
        store.send(.createHousehold(name: name))
    }

    private func open() {
        store.send(.openInviteLink(link: link))
    }
}

private struct MembersCard: View {
    @EnvironmentObject private var store: HouseholdStore
    let household: HouseholdView

    var body: some View {
        KCard {
            Text(household.name)
                .font(Kiesel.TextStyle.item)
                .accessibilityAddTraits(.isHeader)
            Text(household.role).metaStyle()
            Text(store.t("household-members")).font(Kiesel.TextStyle.label)
            if household.members == nil {
                Text(store.t("household-members-loading")).metaStyle()
            }
            ForEach(household.members ?? [], id: \.id) { member in
                Divider()
                HStack(spacing: Kiesel.Space.s3) {
                    VStack(alignment: .leading) {
                        Text(member.you ? "\(member.name) (\(store.t("household-member-you")))" : member.name)
                            .font(Kiesel.TextStyle.label)
                        Text(member.role).metaStyle()
                    }
                    Spacer()
                    if member.canRemove {
                        let busy = household.removing == member.id
                        Button(store.t(busy ? "household-removing" : "household-remove")) {
                            store.send(.removeMember(user: member.id))
                        }
                        .buttonStyle(KButtonStyle(kind: .quiet, small: true))
                        .disabled(household.removing != nil)
                        .accessibilityLabel(member.removeLabel)
                    }
                }
            }
            if let note = household.leaveNote {
                Text(note).metaStyle()
            }
            if household.canLeave {
                let leaving = (household.members ?? []).contains { $0.you && $0.id == household.removing }
                Button(store.t(leaving ? "household-leaving" : "household-leave")) { store.send(.leaveHousehold) }
                    .buttonStyle(KButtonStyle(kind: .quiet, fill: true))
                    .disabled(household.removing != nil)
            }
        }
    }
}

/// The question before leaving or removing someone.
private struct ConfirmCard: View {
    @EnvironmentObject private var store: HouseholdStore
    let confirm: ConfirmView

    var body: some View {
        KCard {
            Text(confirm.title)
                .font(Kiesel.TextStyle.item)
                .accessibilityAddTraits(.isHeader)
            Text(confirm.note).noteStyle()
            Flow {
                Button(confirm.action) { store.send(.confirmHousehold) }
                    .buttonStyle(KButtonStyle())
                Button(store.t("household-cancel")) { store.send(.dismissConfirm) }
                    .buttonStyle(KButtonStyle(kind: .quiet))
            }
        }
    }
}

private struct InvitesCard: View {
    @EnvironmentObject private var store: HouseholdStore
    let invites: InvitesView
    let link: String?
    @State private var chosen: UInt32?
    /// Which link was copied, so that a new one is not said to be.
    @State private var copied: String?

    var body: some View {
        let days = chosen ?? invites.validity.first { $0.isDefault }?.days ?? 1
        KCard {
            Text(store.t("admin-invites")).font(Kiesel.TextStyle.label)
            Text(store.t("household-invites-note")).metaStyle()
            Text(store.t("admin-invite-validity")).font(Kiesel.TextStyle.label)
            KColumnTrack {
                ForEach(invites.validity, id: \.days) { choice in
                    KChoice(selected: days == choice.days, action: { chosen = choice.days }) {
                        Text(choice.label)
                            .font(Kiesel.TextStyle.label)
                            .padding(.horizontal, Kiesel.Space.s4)
                            .frame(maxWidth: .infinity)
                    }
                }
            }
            Button(store.t(invites.creating ? "admin-invite-creating" : "admin-invite-create")) {
                store.send(.createHouseholdInvite(validDays: days))
            }
            .buttonStyle(KButtonStyle(fill: true))
            .disabled(invites.creating)
            if let link {
                newLink(link)
            }
            Text(store.t("admin-invites-open")).font(Kiesel.TextStyle.label)
            if let list = invites.list {
                if list.isEmpty {
                    Text(store.t("admin-invites-none")).metaStyle()
                }
            } else {
                Text(store.t("admin-invites-loading")).metaStyle()
            }
            ForEach(invites.list ?? [], id: \.id) { invite in
                Divider()
                Text(invite.created).metaStyle()
                Text(invite.expires).metaStyle()
                let busy = invites.cancelling == invite.id
                Button(store.t(busy ? "admin-invite-cancelling" : "admin-invite-cancel")) {
                    store.send(.cancelHouseholdInvite(id: invite.id))
                }
                .buttonStyle(KButtonStyle(kind: .quiet, small: true))
                .disabled(invites.cancelling != nil)
                .accessibilityLabel(invite.cancelLabel)
            }
        }
    }

    @ViewBuilder
    private func newLink(_ link: String) -> some View {
        Text(store.t("admin-invite-new")).font(Kiesel.TextStyle.label)
        Text(verbatim: link).textSelection(.enabled)
        Text(store.t("admin-invite-new-note")).metaStyle()
        Flow {
            Button(store.t("admin-invite-copy")) {
                UIPasteboard.general.string = link
                copied = link
            }
            .buttonStyle(KButtonStyle(kind: .outline, small: true))
            Button(store.t("action-dismiss")) { store.send(.dismissHouseholdInviteLink) }
                .buttonStyle(KButtonStyle(kind: .quiet, small: true))
        }
        if copied == link {
            Text(store.t("admin-invite-copied")).metaStyle()
        }
    }
}
