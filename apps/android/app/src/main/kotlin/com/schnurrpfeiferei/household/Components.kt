package com.schnurrpfeiferei.household

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.clickable
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.schnurrpfeiferei.household.design.DarkPalette
import com.schnurrpfeiferei.household.design.LightPalette
import com.schnurrpfeiferei.household.design.Palette
import com.schnurrpfeiferei.household.design.Pebble
import com.schnurrpfeiferei.household.design.Radius
import com.schnurrpfeiferei.household.design.Size
import com.schnurrpfeiferei.household.design.Space
import com.schnurrpfeiferei.household.design.Type
import uniffi.householdcore.Appearance

// The Kiesel components. They hold no state: what is selected or ticked comes
// from the caller. Every value comes from design/tokens.json.

private val LocalPalette = staticCompositionLocalOf { LightPalette }

/** Overrides the focus outline where the usual colour would be too faint. */
private val LocalFocus = staticCompositionLocalOf<Color?> { null }

object Kiesel {
    val palette: Palette
        @Composable get() = LocalPalette.current
}

@Composable
fun isDark(appearance: Appearance): Boolean = when (appearance) {
    Appearance.SYSTEM -> isSystemInDarkTheme()
    Appearance.LIGHT -> false
    Appearance.DARK -> true
}

@Composable
fun KieselTheme(dark: Boolean, content: @Composable () -> Unit) {
    val palette = if (dark) DarkPalette else LightPalette
    // Material is used only for text fields; give it the same colours.
    val base = if (dark) darkColorScheme() else lightColorScheme()
    val colors = base.copy(
        primary = palette.focus,
        background = palette.paper,
        onBackground = palette.ink,
        surface = palette.surface,
        onSurface = palette.ink,
        error = palette.danger,
    )
    CompositionLocalProvider(LocalPalette provides palette) {
        MaterialTheme(colorScheme = colors, content = content)
    }
}

/** A line icon from its path data on a 24 by 24 grid. */
@Composable
fun KIcon(path: String, tint: Color, modifier: Modifier = Modifier, size: Dp = Size.icon) {
    val image = remember(path) {
        ImageVector.Builder(
            defaultWidth = 24.dp,
            defaultHeight = 24.dp,
            viewportWidth = 24f,
            viewportHeight = 24f,
        ).addPath(
            pathData = PathParser().parsePathString(path).toNodes(),
            stroke = SolidColor(Color.Black),
            strokeLineWidth = 1.7f,
            strokeLineCap = StrokeCap.Round,
            strokeLineJoin = StrokeJoin.Round,
        ).build()
    }
    // Decorative: the word beside it, or the button's name, says what it means.
    Icon(image, contentDescription = null, modifier = modifier.size(size), tint = tint)
}

@Composable
fun KText(text: String, style: TextStyle, modifier: Modifier = Modifier, color: Color = Kiesel.palette.ink) {
    Text(text, modifier, style = style, color = color)
}

@Composable
fun NoteText(text: String) = KText(text, Type.note, color = Kiesel.palette.inkSoft)

@Composable
fun MetaText(text: String) = KText(text, Type.meta, color = Kiesel.palette.inkSoft)

/** Clips, outlines while focused from a keyboard, and reacts to a press. */
@Composable
fun Modifier.pressable(shape: Shape, role: Role = Role.Button, onClick: () -> Unit): Modifier {
    val source = remember { MutableInteractionSource() }
    val focused by source.collectIsFocusedAsState()
    val color = LocalFocus.current ?: Kiesel.palette.focus
    val ring = if (focused) color else Color.Transparent
    return clip(shape)
        .border(3.dp, ring, shape)
        .clickable(source, ripple(), role = role, onClick = onClick)
}

enum class ButtonKind { SOLID, QUIET, OUTLINE }

private val pill = RoundedCornerShape(percent = 50)

@Composable
fun KButton(
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    kind: ButtonKind = ButtonKind.SOLID,
    small: Boolean = false,
    enabled: Boolean = true,
) {
    val palette = Kiesel.palette
    val background = if (!enabled) Color.Transparent else when (kind) {
        ButtonKind.SOLID -> palette.inverse
        ButtonKind.QUIET -> palette.sunken
        ButtonKind.OUTLINE -> Color.Transparent
    }
    val content = if (!enabled) palette.inkSoft else when (kind) {
        ButtonKind.SOLID -> palette.onInverse
        else -> palette.ink
    }
    val control = palette.control
    val frame = when {
        // Dashed, and its label says why.
        !enabled -> Modifier
            .drawBehind {
                drawRoundRect(
                    control,
                    cornerRadius = CornerRadius(size.height / 2),
                    style = Stroke(1.5.dp.toPx(), pathEffect = PathEffect.dashPathEffect(floatArrayOf(12f, 8f))),
                )
            }
            .semantics(mergeDescendants = true) {
                role = Role.Button
                disabled()
            }
        else -> Modifier.pressable(pill, onClick = onClick)
    }
    val outline = if (enabled && kind == ButtonKind.OUTLINE) {
        Modifier.border(1.5.dp, control, pill)
    } else {
        Modifier
    }
    Box(
        modifier
            .heightIn(min = if (small) Size.controlSmall else Size.control)
            .background(background, pill)
            .then(outline)
            .then(frame)
            .padding(horizontal = if (small) Space.s4 else Space.s5),
        contentAlignment = Alignment.Center,
    ) {
        KText(label, Type.label, color = content)
    }
}

@Composable
fun KIconButton(path: String, label: String, onClick: () -> Unit) {
    val palette = Kiesel.palette
    Box(
        Modifier
            .size(Size.control)
            .shadow(6.dp, pill, ambientColor = palette.shadow, spotColor = palette.shadow)
            .background(palette.surface, pill)
            .pressable(pill, onClick = onClick)
            .semantics { contentDescription = label },
        contentAlignment = Alignment.Center,
    ) {
        KIcon(path, palette.ink)
    }
}

@Composable
fun KCard(modifier: Modifier = Modifier, flat: Boolean = false, content: @Composable ColumnScope.() -> Unit) {
    val palette = Kiesel.palette
    val shape = RoundedCornerShape(Radius.large)
    val depth = if (flat) {
        Modifier.border(1.dp, palette.line, shape)
    } else {
        Modifier.shadow(6.dp, shape, ambientColor = palette.shadow, spotColor = palette.shadow)
    }
    Column(
        modifier
            .fillMaxWidth()
            .then(depth)
            .background(palette.surface, shape)
            .padding(Space.s5),
        verticalArrangement = Arrangement.spacedBy(Space.s3),
        content = content,
    )
}

/** One item on a soft shape, with a count in its corner. */
@Composable
fun KPebble(count: String, unit: String, area: Color, wash: Color, content: @Composable ColumnScope.() -> Unit) {
    val palette = Kiesel.palette
    val shape = RoundedCornerShape(
        topStart = Pebble.topStart,
        topEnd = Pebble.topEnd,
        bottomEnd = Pebble.bottomEnd,
        bottomStart = Pebble.bottomStart,
    )
    Box(Modifier.fillMaxWidth().padding(top = Space.s2)) {
        Column(
            Modifier
                .fillMaxWidth()
                .shadow(6.dp, shape, ambientColor = palette.shadow, spotColor = palette.shadow)
                .background(palette.surface, shape)
                .padding(start = Space.s5, top = Space.s6, end = Space.s5, bottom = Space.s5),
            verticalArrangement = Arrangement.spacedBy(Space.s2),
            horizontalAlignment = Alignment.CenterHorizontally,
            content = content,
        )
        KToken(count, unit, area, wash, Modifier.align(Alignment.TopEnd))
    }
}

/** A count with its unit written out. */
@Composable
fun KToken(count: String, unit: String, area: Color, wash: Color, modifier: Modifier = Modifier) {
    Column(
        modifier
            .defaultMinSize(Space.s7, Space.s7)
            .background(wash, RoundedCornerShape(Radius.medium))
            .padding(horizontal = Space.s2, vertical = Space.s1)
            .semantics(mergeDescendants = true) {},
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        KText(count, Type.body, color = area)
        KText(unit, Type.meta, color = area)
    }
}

/** Names an area with an icon and a word. Not a button. */
@Composable
fun KChip(icon: String, label: String, area: Color, wash: Color) {
    Row(
        Modifier
            .background(wash, pill)
            .padding(horizontal = Space.s3, vertical = Space.s1),
        horizontalArrangement = Arrangement.spacedBy(Space.s2),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        KIcon(icon, area, size = 14.dp)
        KText(label, Type.label, color = area)
    }
}

/** The whole row toggles. */
@Composable
fun KCheckRow(label: String, amount: String, done: Boolean, tick: String, onToggle: (Boolean) -> Unit) {
    val palette = Kiesel.palette
    val box = RoundedCornerShape(Space.s2)
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = Size.row)
            .toggleable(done, role = Role.Checkbox, onValueChange = onToggle),
        horizontalArrangement = Arrangement.spacedBy(Space.s3),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier
                .size(Space.s5)
                .background(if (done) palette.inverse else Color.Transparent, box)
                .border(1.5.dp, if (done) palette.inverse else palette.control, box),
            contentAlignment = Alignment.Center,
        ) {
            if (done) KIcon(tick, palette.onInverse, size = Space.s4)
        }
        Text(
            label,
            Modifier.weight(1f),
            style = Type.body,
            color = if (done) palette.inkSoft else palette.ink,
            textDecoration = if (done) TextDecoration.LineThrough else null,
        )
        MetaText(amount)
    }
}

/** A visible label above its field; an error adds an icon and text. */
@Composable
fun KField(
    label: String,
    value: String,
    onChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    error: String? = null,
    errorIcon: String? = null,
    keyboardOptions: KeyboardOptions = KeyboardOptions.Default,
    keyboardActions: KeyboardActions = KeyboardActions.Default,
    secret: Boolean = false,
) {
    val palette = Kiesel.palette
    Column(modifier, verticalArrangement = Arrangement.spacedBy(Space.s2)) {
        KText(label, Type.label)
        OutlinedTextField(
            value = value,
            onValueChange = onChange,
            modifier = Modifier
                .fillMaxWidth()
                .semantics { contentDescription = label },
            textStyle = Type.body,
            isError = error != null,
            singleLine = true,
            shape = RoundedCornerShape(Radius.small),
            keyboardOptions = keyboardOptions,
            keyboardActions = keyboardActions,
            visualTransformation = if (secret) {
                androidx.compose.ui.text.input.PasswordVisualTransformation()
            } else {
                androidx.compose.ui.text.input.VisualTransformation.None
            },
            colors = OutlinedTextFieldDefaults.colors(
                focusedContainerColor = palette.surface,
                unfocusedContainerColor = palette.surface,
                errorContainerColor = palette.surface,
                unfocusedBorderColor = palette.control,
                focusedBorderColor = palette.focus,
                errorBorderColor = palette.danger,
            ),
        )
        if (error != null) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(Space.s2),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                errorIcon?.let { KIcon(it, palette.danger) }
                KText(error, Type.label, color = palette.danger)
            }
        }
    }
}

/** The track of a segmented control or week strip. */
@Composable
fun KTrack(modifier: Modifier = Modifier, content: @Composable androidx.compose.foundation.layout.RowScope.() -> Unit) {
    Row(
        modifier
            .background(Kiesel.palette.sunken, pill)
            .padding(Space.s1),
        horizontalArrangement = Arrangement.spacedBy(Space.s1),
        content = content,
    )
}

/** A track for many choices, one per line. */
@Composable
fun KColumnTrack(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    Column(
        modifier
            .background(Kiesel.palette.sunken, RoundedCornerShape(Radius.large))
            .padding(Space.s1),
        verticalArrangement = Arrangement.spacedBy(Space.s1),
        content = content,
    )
}

/** One choice of a track; the selected one is filled. */
@Composable
fun KChoice(
    selected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    minHeight: Dp = Size.segment,
    content: @Composable (Color) -> Unit,
) {
    val palette = Kiesel.palette
    Box(
        modifier
            .heightIn(min = minHeight)
            .clip(pill)
            .background(if (selected) palette.inverse else Color.Transparent)
            .selectable(selected, role = Role.RadioButton, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        content(if (selected) palette.onInverse else palette.inkSoft)
    }
}

/** Progress, which the caller must also state in text. */
@Composable
fun KMeter(fraction: Float, name: String, area: Color) {
    val palette = Kiesel.palette
    Box(
        Modifier
            .fillMaxWidth()
            .height(10.dp)
            .clip(pill)
            .background(palette.sunken)
            .border(1.dp, palette.line, pill)
            .semantics {
                contentDescription = name
                progressBarRangeInfo = ProgressBarRangeInfo(fraction, 0f..1f)
            },
    ) {
        Box(
            Modifier
                .fillMaxHeight()
                .fillMaxWidth(fraction.coerceIn(0f, 1f))
                .background(area, pill),
        )
    }
}

/** The inverse card that holds one suggestion. */
@Composable
fun KHint(content: @Composable ColumnScope.() -> Unit) {
    val palette = Kiesel.palette
    CompositionLocalProvider(LocalFocus provides palette.onInverse) {
        Column(
            Modifier
                .fillMaxWidth()
                .background(palette.inverse, RoundedCornerShape(Radius.medium))
                .padding(Space.s4),
            verticalArrangement = Arrangement.spacedBy(Space.s3),
            content = content,
        )
    }
}
