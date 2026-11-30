package com.schnurrpfeiferei.household

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import android.os.LocaleList
import uniffi.householdcore.Language
import uniffi.householdcore.TextArg
import uniffi.householdcore.TextValue
import uniffi.householdcore.Texts

/** The texts of the snapshot's language. Every visible text comes from them. */
val LocalTexts = staticCompositionLocalOf { Texts(Language.EN) }

@Composable
fun ProvideTexts(language: Language, content: @Composable () -> Unit) {
    val texts = remember(language) { Texts(language) }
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
