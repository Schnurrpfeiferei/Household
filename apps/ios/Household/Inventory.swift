import SwiftUI

/// What the inventory page is showing besides its list.
private enum ItemForm: Identifiable, Equatable {
    case adding
    case editing(String)

    var id: String {
        switch self {
        case .adding: "adding"
        case .editing(let id): "editing-\(id)"
        }
    }
}

/// The Home area: the pages this app has, then the page that is open. Sections
/// without a page here are not offered.
struct HomePage: View {
    @EnvironmentObject private var store: HouseholdStore
    let snapshot: HouseholdSnapshot

    var body: some View {
        if snapshot.homeSection == .inventory {
            InventoryPage(snapshot: snapshot)
        } else {
            ForEach(snapshot.homeOverview.filter { $0.section == .inventory }, id: \.section) { entry in
                KCard {
                    Button(store.t("home-section-inventory")) {
                        store.send(.openHomeSection(section: entry.section))
                    }
                    .buttonStyle(KButtonStyle(kind: .outline))
                    if let count = entry.count { Text(String(count)).metaStyle() }
                }
            }
        }
    }
}

/// The home inventory: search, add, edit and delete. The core decides what is
/// shown and works the same without a connection; this draws rows and forwards
/// input.
private struct InventoryPage: View {
    @EnvironmentObject private var store: HouseholdStore
    let snapshot: HouseholdSnapshot
    @State private var form: ItemForm?
    @State private var query = ""
    /// The form was sent, and `saved` was this when it was.
    @State private var awaiting: UInt32?

    var body: some View {
        if let inventory = snapshot.inventory {
            content(inventory)
        }
    }

    @ViewBuilder
    private func content(_ inventory: InventoryView) -> some View {
        Text(store.t("inventory-heading")).font(Kiesel.TextStyle.label)
        Button(store.t("inventory-add")) { form = .adding }
            .buttonStyle(KButtonStyle())
        KField(label: store.t("inventory-search"), text: $query)
            .onChange(of: query) { _, text in
                store.send(.setInventorySearch(query: text))
            }
            .onAppear { query = snapshot.itemQuery }
        if inventory.rows.isEmpty {
            let none = inventory.total == 0
            KCard(flat: true) {
                Text(store.t(none ? "inventory-empty-title" : "inventory-no-match-title"))
                    .font(Kiesel.TextStyle.item)
                Text(store.t(none ? "inventory-empty-note" : "inventory-no-match-note")).noteStyle()
            }
        } else {
            KCard {
                ForEach(inventory.rows, id: \.id) { row in
                    ItemRowView(row: row) { form = .editing(row.id) }
                }
            }
        }
        Color.clear.frame(height: 0)
            // Accepted: the dialog closes. Refused: it stays, and the core's
            // message says what is wrong.
            .onChange(of: inventory.saved) { _, saved in
                if awaiting != nil, awaiting != saved {
                    awaiting = nil
                    form = nil
                }
            }
            // The item being edited was deleted elsewhere.
            .onChange(of: inventory.rows.map(\.id)) { _, ids in
                if case .editing(let id) = form, !ids.contains(id) { form = nil }
            }
            .sheet(item: $form, onDismiss: { awaiting = nil }) { open in
                ItemFormView(
                    row: row(for: open, in: inventory),
                    error: snapshot.error,
                    onSend: { awaiting = inventory.saved },
                    onCancel: { form = nil }
                )
            }
    }

    private func row(for form: ItemForm, in inventory: InventoryView) -> InventoryRow? {
        if case .editing(let id) = form { return inventory.rows.first { $0.id == id } }
        return nil
    }
}

private struct ItemRowView: View {
    @EnvironmentObject private var store: HouseholdStore
    let row: InventoryRow
    let onEdit: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: Kiesel.Space.s1) {
            Text(row.quantity > 1 ? "\(row.name) · ×\(row.quantity)" : row.name)
                .font(Kiesel.TextStyle.item)
            if let place = row.place { Text(place).noteStyle() }
            if let note = row.note { Text(note).noteStyle() }
            if row.waiting { Text(store.t("tasks-waiting")).metaStyle() }
            Flow(spacing: Kiesel.Space.s2) {
                // The name of each control starts with its visible word and says
                // which item it is for.
                Button(store.t("inventory-edit"), action: onEdit)
                    .buttonStyle(KButtonStyle(kind: .quiet, small: true))
                    .accessibilityLabel(row.editLabel)
                Button(store.t("inventory-delete")) { store.send(.deleteItem(id: row.id)) }
                    .buttonStyle(KButtonStyle(kind: .quiet, small: true))
                    .accessibilityLabel(row.deleteLabel)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

private struct ItemFormView: View {
    @EnvironmentObject private var store: HouseholdStore
    let row: InventoryRow?
    let error: String?
    let onSend: () -> Void
    let onCancel: () -> Void
    @State private var name = ""
    @State private var place = ""
    // A new item is one, unless said otherwise.
    @State private var quantity = "1"
    @State private var note = ""

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Kiesel.Space.s3) {
                Text(store.t(row == nil ? "inventory-add-heading" : "inventory-edit-heading"))
                    .font(Kiesel.TextStyle.item)
                    .accessibilityAddTraits(.isHeader)
                KField(label: store.t("inventory-field-name"), text: $name)
                KField(label: store.t("inventory-field-place"), text: $place)
                KField(label: store.t("inventory-field-quantity"), text: $quantity)
                    .keyboardType(.numberPad)
                KField(label: store.t("inventory-field-note"), text: $note)
                if let error { ErrorLine(error: error) }
                Flow(spacing: Kiesel.Space.s2) {
                    Button(store.t(row == nil ? "inventory-add" : "inventory-save"), action: save)
                        .buttonStyle(KButtonStyle())
                    Button(store.t("inventory-cancel"), action: onCancel)
                        .buttonStyle(KButtonStyle(kind: .outline))
                }
            }
            .padding(Kiesel.Size.gutter)
        }
        .background(Kiesel.paper.ignoresSafeArea())
        .onAppear {
            guard let row else { return }
            name = row.name
            place = row.place ?? ""
            quantity = String(row.quantity)
            note = row.note ?? ""
        }
    }

    private func save() {
        let optional = { (text: String) in
            text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? nil : text
        }
        // Anything that is not a whole number goes as 0, which the core refuses
        // with its message, instead of a guess being saved.
        let count = UInt32(quantity.trimmingCharacters(in: .whitespaces)) ?? 0
        onSend()
        if let row {
            store.send(.editItem(id: row.id, name: name, place: optional(place), quantity: count, note: optional(note)))
        } else {
            store.send(.addItem(name: name, place: optional(place), quantity: count, note: optional(note)))
        }
    }
}
