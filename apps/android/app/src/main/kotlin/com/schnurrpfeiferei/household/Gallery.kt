package com.schnurrpfeiferei.household

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.foundation.layout.padding
import com.schnurrpfeiferei.household.design.IconPath
import com.schnurrpfeiferei.household.design.Size
import com.schnurrpfeiferei.household.design.Space
import com.schnurrpfeiferei.household.design.Type

private val ranges = listOf("Week", "Month", "Year")
private val days = listOf("Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun")

/** Examples of every component. Their state lives here only; nothing is saved. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColumnScope.Gallery() {
    val palette = Kiesel.palette
    var range by rememberSaveable { mutableIntStateOf(0) }
    var day by rememberSaveable { mutableIntStateOf(0) }
    var oatMilk by rememberSaveable { mutableStateOf(true) }
    var lemons by rememberSaveable { mutableStateOf(false) }
    var hint by rememberSaveable { mutableStateOf(true) }
    var name by rememberSaveable { mutableStateOf("Lemon orzo") }
    var amount by rememberSaveable { mutableStateOf("12,x") }

    NoteText("Examples only. Nothing here is saved.")
    KCard {
        KText("Buttons", Type.label)
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(Space.s3),
            verticalArrangement = Arrangement.spacedBy(Space.s3),
        ) {
            KButton("Solid", {})
            KButton("Quiet", {}, kind = ButtonKind.QUIET)
            KButton("Outline", {}, kind = ButtonKind.OUTLINE)
            KButton("Small", {}, kind = ButtonKind.OUTLINE, small = true)
            KButton("Disabled: example only", {}, enabled = false)
            KIconButton(IconPath.plus, "Add") {}
        }
        KText("Segmented control", Type.label)
        KTrack(Modifier.selectableGroup()) {
            ranges.forEachIndexed { index, label ->
                KChoice(range == index, { range = index }) { color ->
                    KText(label, Type.label, Modifier.padding(horizontal = Space.s4), color)
                }
            }
        }
        KText("Week strip", Type.label)
        KTrack(Modifier.fillMaxWidth().selectableGroup()) {
            days.forEachIndexed { index, weekday ->
                KChoice(day == index, { day = index }, Modifier.weight(1f), minHeight = Size.row) { color ->
                    Column(horizontalAlignment = Alignment.CenterHorizontally) {
                        KText(weekday, Type.meta, color = color)
                        KText("${index + 1}", Type.item, color = color)
                    }
                }
            }
        }
    }
    KCard {
        KText("Area chips", Type.label)
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(Space.s3),
            verticalArrangement = Arrangement.spacedBy(Space.s3),
        ) {
            KChip(IconPath.recipes, "Recipes", palette.recipes, palette.recipesWash)
            KChip(IconPath.kitchen, "Cooking", palette.cooking, palette.cookingWash)
            KChip(IconPath.money, "Money", palette.money, palette.moneyWash)
            KChip(IconPath.home, "Home", palette.home, palette.homeWash)
        }
        KText("Checklist", Type.label)
        KCheckRow("Oat milk", "2 l", oatMilk, IconPath.tick) { oatMilk = it }
        KCheckRow("Lemons", "4", lemons, IconPath.tick) { lemons = it }
        KText("Meter", Type.label)
        KMeter(286f / 450f, "286 of 450", palette.money)
        MetaText("286 of 450")
    }
    KCard {
        KField("Recipe name", name, { name = it })
        KField(
            "Amount",
            amount,
            { amount = it },
            error = "Enter a number, like 12,50",
            errorIcon = IconPath.warn,
        )
    }
    KPebble("6", "weeks", palette.home, palette.homeWash) {
        KChip(IconPath.home, "Home", palette.home, palette.homeWash)
        KText("Water the plants", Type.item)
        NoteText("every Friday")
        KButton("Done", {}, kind = ButtonKind.QUIET, small = true)
    }
    if (hint) {
        KHint {
            Row(horizontalArrangement = Arrangement.spacedBy(Space.s2)) {
                KIcon(IconPath.idea, palette.onInverse)
                KText("Suggestion", Type.label, color = palette.onInverse)
            }
            KText("Thursday is free.", Type.item, color = palette.onInverse)
            Row(horizontalArrangement = Arrangement.spacedBy(Space.s3)) {
                KButton("Show me", {}, kind = ButtonKind.QUIET, small = true)
                KButton("Not now", { hint = false }, kind = ButtonKind.QUIET, small = true)
            }
        }
    }
}
