package com.schnurrpfeiferei.household

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import android.os.LocaleList
import java.util.Locale
import java.util.TimeZone
import uniffi.householdcore.HouseholdEvent
import uniffi.householdcore.Language
import uniffi.householdcore.TextArg
import uniffi.householdcore.TextValue
import uniffi.householdcore.Texts

/** The texts of the snapshot's language. Every visible text comes from them. */
val LocalTexts = staticCompositionLocalOf { Texts(Language.EN, "en-US") }

@Composable
fun ProvideTexts(language: Language, formatLocale: String, content: @Composable () -> Unit) {
    val texts = remember(language, formatLocale) { Texts(language, formatLocale) }
    CompositionLocalProvider(LocalTexts provides texts, content = content)
}

/** The text for a catalog key, in English if the language lacks it. */
@Composable
fun t(key: String): String = LocalTexts.current.get(key)

/** A text with placeholders; numbers are written for the language. */
@Composable
fun t(key: String, vararg args: Pair<String, Any>): String =
    LocalTexts.current.format(
        key,
        args.map { (name, value) ->
            TextArg(
                name,
                if (value is Number) TextValue.Number(value.toDouble()) else TextValue.Text(value.toString()),
            )
        },
    )

/** The device's preferred languages, most preferred first. */
fun deviceLanguages(locales: LocaleList = LocaleList.getDefault()): List<String> =
    locales.toLanguageTags().split(",").filter { it.isNotEmpty() }

/** How this device writes dates and numbers, and its distance from UTC. */
fun deviceRegion(): HouseholdEvent = HouseholdEvent.DeviceRegion(
    Locale.getDefault(Locale.Category.FORMAT).toLanguageTag(),
    TimeZone.getDefault().getOffset(System.currentTimeMillis()) / 60_000,
)
