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
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import uniffi.householdcore.CalendarDate

/** Catalog keys of the segmented control's choices. */
private val ranges = listOf("range-week", "range-month", "range-year")

/** The first day of the example week strip. */
private val week = CalendarDate(2026, 11u, 30u)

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
    val texts = LocalTexts.current
    // The example name follows the language.
    var name by rememberSaveable(texts.language()) { mutableStateOf(texts.get("example-recipe")) }
    var amount by rememberSaveable { mutableStateOf("12,x") }

    NoteText(t("gallery-note"))
    KCard {
        KText(t("gallery-buttons"), Type.label)
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(Space.s3),
            verticalArrangement = Arrangement.spacedBy(Space.s3),
        ) {
            KButton(t("button-solid"), {})
            KButton(t("button-quiet"), {}, kind = ButtonKind.QUIET)
            KButton(t("button-outline"), {}, kind = ButtonKind.OUTLINE)
            KButton(t("button-small"), {}, kind = ButtonKind.OUTLINE, small = true)
            KButton(t("button-disabled"), {}, enabled = false)
            KIconButton(IconPath.plus, t("action-add")) {}
        }
        KText(t("gallery-segmented"), Type.label)
        KTrack(Modifier.selectableGroup()) {
            ranges.forEachIndexed { index, key ->
                KChoice(range == index, { range = index }) { color ->
                    KText(t(key), Type.label, Modifier.padding(horizontal = Space.s4), color)
                }
            }
        }
        KText(t("gallery-week-strip"), Type.label)
        KTrack(Modifier.fillMaxWidth().selectableGroup()) {
            texts.week(week).forEachIndexed { index, weekDay ->
                KChoice(
                    day == index,
                    { day = index },
                    Modifier.weight(1f).semantics(mergeDescendants = true) { contentDescription = weekDay.name },
                    minHeight = Size.row,
                ) { color ->
                    Column(horizontalAlignment = Alignment.CenterHorizontally) {
                        KText(weekDay.weekday, Type.meta, color = color)
                        KText(weekDay.number, Type.item, color = color)
                    }
                }
            }
        }
    }
    KCard {
        KText(t("gallery-chips"), Type.label)
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(Space.s3),
            verticalArrangement = Arrangement.spacedBy(Space.s3),
        ) {
            KChip(IconPath.recipes, t("chip-recipes"), palette.recipes, palette.recipesWash)
            KChip(IconPath.kitchen, t("chip-cooking"), palette.cooking, palette.cookingWash)
            KChip(IconPath.money, t("area-money"), palette.money, palette.moneyWash)
            KChip(IconPath.home, t("area-home"), palette.home, palette.homeWash)
        }
        KText(t("gallery-checklist"), Type.label)
        KCheckRow(t("item-oat-milk"), t("quantity-litres", "amount" to 2), oatMilk, IconPath.tick) { oatMilk = it }
        KCheckRow(t("item-lemons"), texts.number(4.0, null), lemons, IconPath.tick) { lemons = it }
        KText(t("gallery-meter"), Type.label)
        val spent = t(
            "meter-spent",
            "spent" to texts.amount(28600, "EUR"),
            "budget" to texts.amount(45000, "EUR"),
        )
        KMeter(286f / 450f, spent, palette.money)
        MetaText(spent)
    }
    KCard {
        KField(t("field-recipe-name"), name, { name = it })
        KField(
            t("field-amount"),
            amount,
            { amount = it },
            error = t("error-not-a-number", "example" to texts.number(12.5, 2u)),
            errorIcon = IconPath.warn,
        )
    }
    KPebble(texts.number(6.0, null), t("token-weeks", "count" to 6), palette.home, palette.homeWash) {
        KChip(IconPath.home, t("area-home"), palette.home, palette.homeWash)
        KText(t("chore-water-plants"), Type.item)
        NoteText(t("chore-every-friday"))
        KButton(t("action-done"), {}, kind = ButtonKind.QUIET, small = true)
    }
    if (hint) {
        KHint {
            Row(horizontalArrangement = Arrangement.spacedBy(Space.s2)) {
                KIcon(IconPath.idea, palette.onInverse)
                KText(t("hint-suggestion"), Type.label, color = palette.onInverse)
            }
            KText(t("hint-thursday-free"), Type.item, color = palette.onInverse)
            Row(horizontalArrangement = Arrangement.spacedBy(Space.s3)) {
                KButton(t("hint-show-me"), {}, kind = ButtonKind.QUIET, small = true)
                KButton(t("hint-not-now"), { hint = false }, kind = ButtonKind.QUIET, small = true)
            }
        }
    }
}
