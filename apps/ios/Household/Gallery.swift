import SwiftUI

/// Examples of every component. Their state lives here only; nothing is saved.
struct GalleryView: View {
    @EnvironmentObject private var store: HouseholdStore
    @State private var range = 0
    @State private var day = 0
    @State private var oatMilk = true
    @State private var lemons = false
    @State private var showHint = true
    @State private var name = ""
    @State private var amount = "12,x"

    /// Catalog keys of the segmented control's choices.
    private let ranges = ["range-week", "range-month", "range-year"]
    /// The first day of the example week strip.
    private let week = CalendarDate(year: 2026, month: 11, day: 30)

    var body: some View {
        Text(store.t("gallery-note")).noteStyle()
        buttons
        lists
        KCard {
            KField(label: store.t("field-recipe-name"), text: $name)
            KField(
                label: store.t("field-amount"),
                text: $amount,
                error: store.t(
                    "error-not-a-number",
                    ["example": .text(text: store.texts.number(value: 12.5, fractionDigits: 2))]
                )
            )
        }
        // The example name follows the language.
        .onAppear { name = store.t("example-recipe") }
        .onChange(of: store.texts.language()) { _, _ in name = store.t("example-recipe") }
        KPebble(
            count: store.texts.number(value: 6, fractionDigits: nil),
            unit: store.t("token-weeks", ["count": .number(number: 6)]),
            area: Kiesel.home,
            wash: Kiesel.homeWash
        ) {
            KChip(icon: "home", label: store.t("area-home"), area: Kiesel.home, wash: Kiesel.homeWash)
            Text(store.t("chore-water-plants")).font(Kiesel.TextStyle.item)
            Text(store.t("chore-every-friday")).noteStyle()
            Button(store.t("action-done")) {}.buttonStyle(KButtonStyle(kind: .quiet, small: true))
        }
        if showHint {
            KHint {
                HStack(spacing: Kiesel.Space.s2) {
                    KIcon(name: "idea")
                    Text(store.t("hint-suggestion")).font(Kiesel.TextStyle.label)
                }
                Text(store.t("hint-thursday-free")).font(Kiesel.TextStyle.item)
                HStack(spacing: Kiesel.Space.s3) {
                    Button(store.t("hint-show-me")) {}
                    Button(store.t("hint-not-now")) { showHint = false }
                }
                .buttonStyle(KButtonStyle(kind: .quiet, small: true))
            }
        }
    }

    private var buttons: some View {
        KCard {
            Text(store.t("gallery-buttons")).font(Kiesel.TextStyle.label)
            Flow {
                Button(store.t("button-solid")) {}.buttonStyle(KButtonStyle())
                Button(store.t("button-quiet")) {}.buttonStyle(KButtonStyle(kind: .quiet))
                Button(store.t("button-outline")) {}.buttonStyle(KButtonStyle(kind: .outline))
                Button(store.t("button-small")) {}.buttonStyle(KButtonStyle(kind: .outline, small: true))
                Button(store.t("button-disabled")) {}.buttonStyle(KButtonStyle()).disabled(true)
                KIconButton(icon: "plus", label: store.t("action-add")) {}
            }
            Text(store.t("gallery-segmented")).font(Kiesel.TextStyle.label)
            KTrack {
                ForEach(ranges.indices, id: \.self) { index in
                    KChoice(selected: range == index, action: { range = index }) {
                        Text(store.t(ranges[index]))
                            .font(Kiesel.TextStyle.label)
                            .padding(.horizontal, Kiesel.Space.s4)
                    }
                }
            }
            Text(store.t("gallery-week-strip")).font(Kiesel.TextStyle.label)
            KTrack {
                let days = store.texts.week(first: week)
                ForEach(days.indices, id: \.self) { index in
                    KChoice(
                        selected: day == index,
                        minHeight: Kiesel.Size.row,
                        action: { day = index }
                    ) {
                        VStack(spacing: 0) {
                            Text(days[index].weekday).font(Kiesel.TextStyle.meta)
                            Text(days[index].number).font(Kiesel.TextStyle.item)
                        }
                        .frame(maxWidth: .infinity)
                        .accessibilityElement(children: .ignore)
                        .accessibilityLabel(days[index].name)
                    }
                }
            }
        }
    }

    private var lists: some View {
        KCard {
            Text(store.t("gallery-chips")).font(Kiesel.TextStyle.label)
            Flow {
                KChip(icon: "recipes", label: store.t("chip-recipes"), area: Kiesel.recipes, wash: Kiesel.recipesWash)
                KChip(icon: "kitchen", label: store.t("chip-cooking"), area: Kiesel.cooking, wash: Kiesel.cookingWash)
                KChip(icon: "money", label: store.t("area-money"), area: Kiesel.money, wash: Kiesel.moneyWash)
                KChip(icon: "home", label: store.t("area-home"), area: Kiesel.home, wash: Kiesel.homeWash)
            }
            Text(store.t("gallery-checklist")).font(Kiesel.TextStyle.label)
            Toggle(store.t("item-oat-milk"), isOn: $oatMilk)
                .toggleStyle(KCheckStyle(amount: store.t("quantity-litres", ["amount": .number(number: 2)])))
            Toggle(store.t("item-lemons"), isOn: $lemons)
                .toggleStyle(KCheckStyle(amount: store.texts.number(value: 4, fractionDigits: nil)))
            Text(store.t("gallery-meter")).font(Kiesel.TextStyle.label)
            KMeter(fraction: 286.0 / 450.0, name: spent, area: Kiesel.money)
            Text(spent).metaStyle()
        }
    }

    private var spent: String {
        store.t("meter-spent", [
            "spent": .text(text: store.texts.amount(minorUnits: 28600, currency: "EUR")),
            "budget": .text(text: store.texts.amount(minorUnits: 45000, currency: "EUR")),
        ])
    }
}
