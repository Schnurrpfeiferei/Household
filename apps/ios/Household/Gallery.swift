import SwiftUI

/// Examples of every component. Their state lives here only; nothing is saved.
struct GalleryView: View {
    @State private var range = 0
    @State private var day = 0
    @State private var oatMilk = true
    @State private var lemons = false
    @State private var showHint = true
    @State private var name = "Lemon orzo"
    @State private var amount = "12,x"

    private let ranges = ["Week", "Month", "Year"]
    private let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]

    var body: some View {
        Text("Examples only. Nothing here is saved.").noteStyle()
        buttons
        lists
        KCard {
            KField(label: "Recipe name", text: $name)
            KField(label: "Amount", text: $amount, error: "Enter a number, like 12,50")
        }
        KPebble(count: "6", unit: "weeks", area: Kiesel.home, wash: Kiesel.homeWash) {
            KChip(icon: "home", label: "Home", area: Kiesel.home, wash: Kiesel.homeWash)
            Text("Water the plants").font(Kiesel.TextStyle.item)
            Text("every Friday").noteStyle()
            Button("Done") {}.buttonStyle(KButtonStyle(kind: .quiet, small: true))
        }
        if showHint {
            KHint {
                HStack(spacing: Kiesel.Space.s2) {
                    KIcon(name: "idea")
                    Text("Suggestion").font(Kiesel.TextStyle.label)
                }
                Text("Thursday is free.").font(Kiesel.TextStyle.item)
                HStack(spacing: Kiesel.Space.s3) {
                    Button("Show me") {}
                    Button("Not now") { showHint = false }
                }
                .buttonStyle(KButtonStyle(kind: .quiet, small: true))
            }
        }
    }

    private var buttons: some View {
        KCard {
            Text("Buttons").font(Kiesel.TextStyle.label)
            Flow {
                Button("Solid") {}.buttonStyle(KButtonStyle())
                Button("Quiet") {}.buttonStyle(KButtonStyle(kind: .quiet))
                Button("Outline") {}.buttonStyle(KButtonStyle(kind: .outline))
                Button("Small") {}.buttonStyle(KButtonStyle(kind: .outline, small: true))
                Button("Disabled: example only") {}.buttonStyle(KButtonStyle()).disabled(true)
                KIconButton(icon: "plus", label: "Add") {}
            }
            Text("Segmented control").font(Kiesel.TextStyle.label)
            KTrack {
                ForEach(ranges.indices, id: \.self) { index in
                    KChoice(selected: range == index, action: { range = index }) {
                        Text(ranges[index])
                            .font(Kiesel.TextStyle.label)
                            .padding(.horizontal, Kiesel.Space.s4)
                    }
                }
            }
            Text("Week strip").font(Kiesel.TextStyle.label)
            KTrack {
                ForEach(days.indices, id: \.self) { index in
                    KChoice(
                        selected: day == index,
                        minHeight: Kiesel.Size.row,
                        action: { day = index }
                    ) {
                        VStack(spacing: 0) {
                            Text(days[index]).font(Kiesel.TextStyle.meta)
                            Text("\(index + 1)").font(Kiesel.TextStyle.item)
                        }
                        .frame(maxWidth: .infinity)
                    }
                }
            }
        }
    }

    private var lists: some View {
        KCard {
            Text("Area chips").font(Kiesel.TextStyle.label)
            Flow {
                KChip(icon: "recipes", label: "Recipes", area: Kiesel.recipes, wash: Kiesel.recipesWash)
                KChip(icon: "kitchen", label: "Cooking", area: Kiesel.cooking, wash: Kiesel.cookingWash)
                KChip(icon: "money", label: "Money", area: Kiesel.money, wash: Kiesel.moneyWash)
                KChip(icon: "home", label: "Home", area: Kiesel.home, wash: Kiesel.homeWash)
            }
            Text("Checklist").font(Kiesel.TextStyle.label)
            Toggle("Oat milk", isOn: $oatMilk).toggleStyle(KCheckStyle(amount: "2 l"))
            Toggle("Lemons", isOn: $lemons).toggleStyle(KCheckStyle(amount: "4"))
            Text("Meter").font(Kiesel.TextStyle.label)
            KMeter(fraction: 286.0 / 450.0, name: "286 of 450", area: Kiesel.money)
            Text("286 of 450").metaStyle()
        }
    }
}
