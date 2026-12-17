// The building blocks every screen uses: the Kiesel design system (see
// docs/design/DESIGN-SYSTEM.md), whose values live in tokens.json. Text keeps
// 4.5:1 contrast and controls 3:1; state is never shown by colour alone.

import { useState, type ReactNode } from 'react';
import {
  Platform,
  Pressable,
  StyleSheet,
  Text as NativeText,
  TextInput as NativeTextInput,
  View,
  type TextInputProps,
  type TextProps,
  type TextStyle,
} from 'react-native';
import Svg, { Path } from 'react-native-svg';

import tokens from './tokens.json';

type Scheme = 'light' | 'dark';
export type { Scheme };

const names = Object.keys(tokens.colors) as (keyof typeof tokens.colors)[];
const paletteOf = (scheme: Scheme) =>
  Object.fromEntries(names.map((n) => [n, tokens.colors[n][scheme]])) as Record<keyof typeof tokens.colors, string>;

/** The fonts the app loads, by the names the styles use. */
export const fontFiles = {
  'Figtree-Regular': require('../../assets/fonts/figtree/Figtree-Regular.ttf'),
  'Figtree-Medium': require('../../assets/fonts/figtree/Figtree-Medium.ttf'),
  'Figtree-SemiBold': require('../../assets/fonts/figtree/Figtree-SemiBold.ttf'),
  'Figtree-Bold': require('../../assets/fonts/figtree/Figtree-Bold.ttf'),
  'Newsreader-Regular': require('../../assets/fonts/newsreader/Newsreader16pt-Regular.ttf'),
  'Newsreader-Medium': require('../../assets/fonts/newsreader/Newsreader16pt-Medium.ttf'),
  'Newsreader-Italic': require('../../assets/fonts/newsreader/Newsreader16pt-Italic.ttf'),
};

/** The look of each kind of text: [tokens.type]. */
export const type = Object.fromEntries(
  Object.entries(tokens.type).map(([name, t]) => [
    name,
    { size: t.size, line: t.line, weight: t.weight, serif: t.font === 'voice', italic: t.italic },
  ]),
) as Record<keyof typeof tokens.type, { size: number; line: number; weight: number; serif: boolean; italic: boolean }>;

const fontFor = (serif: boolean, weight: number, italic: boolean): string => {
  if (serif) return italic ? 'Newsreader-Italic' : weight >= 500 ? 'Newsreader-Medium' : 'Newsreader-Regular';
  return weight >= 700 ? 'Figtree-Bold' : weight >= 600 ? 'Figtree-SemiBold' : weight >= 500 ? 'Figtree-Medium' : 'Figtree-Regular';
};

/** Gives a text style the font file for its weight, since React Native picks files by name. */
function withFont(style: TextProps['style'], base: { serif?: boolean }): TextStyle {
  const flat = (StyleSheet.flatten(style) ?? {}) as TextStyle;
  const weight = Number(flat.fontWeight ?? 400);
  const { fontWeight: _w, fontStyle, ...rest } = flat;
  const serif = flat.fontFamily === 'voice' || base.serif === true;
  return { ...rest, fontFamily: fontFor(serif, weight, fontStyle === 'italic') };
}

export const space = tokens.space;
export const radius = tokens.radius;
export const size = tokens.size;

const shadows = {
  light: '0 1px 2px rgba(60,45,20,0.06), 0 10px 28px rgba(60,45,20,0.09)',
  dark: '0 1px 2px rgba(0,0,0,0.4), 0 10px 28px rgba(0,0,0,0.35)',
};

/** The colours in use. Filled in place by [applyScheme], so screens read them when they draw. */
export const colors = {
  ...paletteOf('light'),
  // Names the screens already use.
  background: '',
  text: '',
  muted: '',
  primary: '',
  onPrimary: '',
  border: '',
  error: '',
  shadow: shadows.light,
};

const alias = () => {
  colors.background = colors.paper;
  colors.text = colors.ink;
  colors.muted = colors['ink-soft'];
  colors.primary = colors.inverse;
  colors.onPrimary = colors['on-inverse'];
  colors.border = colors.control;
  colors.error = colors.danger;
};
alias();

/** Text in the colour of the current scheme, in the body face unless a style says otherwise. */
export function Text({ style, ...rest }: TextProps) {
  return (
    <NativeText
      style={[
        { color: colors.text, fontSize: type.body.size, lineHeight: type.body.line },
        withFont(style, {}),
      ]}
      {...rest}
    />
  );
}

/** Focus state for a frame drawn around a field: `[focused, handlers]` to spread on the field. */
export function useFocusRing(): [boolean, { onFocus: () => void; onBlur: () => void }] {
  const [focused, setFocused] = useState(false);
  return [focused, { onFocus: () => setFocused(true), onBlur: () => setFocused(false) }];
}

/** The border of a focused frame: thicker and in ink, so focus never depends on colour alone. */
export const focusBorder = (focused: boolean) => (focused ? { borderColor: colors.ink, borderWidth: 2 } : null);

// The browser's own focus outline is replaced by the field's border (#197).
const noOutline = Platform.OS === 'web' ? ({ outlineStyle: 'none' } as unknown as TextStyle) : null;

/**
 * A text field in the colours of the current scheme. A field with its own border shows focus
 * with a thicker ink border; a field inside a frame leaves that to the frame (`useFocusRing`).
 */
export function TextInput({ style, onFocus, onBlur, ...rest }: TextInputProps) {
  const [focused, setFocused] = useState(false);
  const bordered = Number((StyleSheet.flatten(style) ?? {}).borderWidth ?? 0) > 0;
  return (
    <NativeTextInput
      placeholderTextColor={colors.muted}
      onFocus={(e) => {
        setFocused(true);
        onFocus?.(e);
      }}
      onBlur={(e) => {
        setFocused(false);
        onBlur?.(e);
      }}
      style={[{ color: colors.text, fontFamily: 'Figtree-Regular', fontSize: type.body.size }, style, noOutline, bordered && focusBorder(focused)]}
      {...rest}
    />
  );
}

/** One of the drawn icons of tokens.json. */
export function Icon({ name, size: px = tokens.size.icon, color }: { name: keyof typeof tokens.icons; size?: number; color?: string }) {
  return (
    <View accessibilityElementsHidden importantForAccessibility="no-hide-descendants" aria-hidden>
    <Svg width={px} height={px} viewBox="0 0 24 24" fill="none">
      <Path
        d={tokens.icons[name]}
        stroke={color ?? colors.text}
        strokeWidth={1.7}
        strokeLinecap="round"
        strokeLinejoin="round"
        fill="none"
      />
    </Svg>
    </View>
  );
}

export function Heading({ children, small }: { children: ReactNode; small?: boolean }) {
  return (
    <Text accessibilityRole="header" style={small ? styles.subheading : styles.heading}>
      {children}
    </Text>
  );
}

/** A lifted surface, for a screen's forms and summaries. */
export function Card({ children, flat, gap = space.s3 }: { children: ReactNode; flat?: boolean; gap?: number }) {
  return <View style={[styles.sheet, flat && styles.sheetFlat, { gap }]}>{children}</View>;
}

export function Button({
  label,
  a11y,
  onPress,
  primary,
  outline,
  small,
  disabled,
}: {
  label: string;
  /** What a screen reader says. It starts with the visible label. */
  a11y?: string;
  onPress: () => void;
  /** The main action: solid ink. One per surface. */
  primary?: boolean;
  outline?: boolean;
  small?: boolean;
  disabled?: boolean;
}) {
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={a11y ?? label}
      accessibilityState={{ disabled: !!disabled }}
      disabled={disabled}
      onPress={onPress}
      hitSlop={small ? (size.touch - size['control-small']) / 2 : undefined}
      style={({ pressed }) => [
        styles.button,
        primary ? styles.primary : outline ? styles.outline : null,
        small && styles.small,
        pressed && { transform: [{ scale: 0.97 }] },
        disabled && styles.disabled,
      ]}
    >
      <Text style={[styles.buttonText, primary && !disabled && styles.primaryText, disabled && { color: colors['ink-soft'] }, small && { fontSize: type.label.size }]}>{label}</Text>
    </Pressable>
  );
}

/** A round button with an icon only; `label` is what a screen reader says. */
export function IconButton({ icon, label, onPress }: { icon: keyof typeof tokens.icons; label: string; onPress: () => void }) {
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={label}
      onPress={onPress}
      style={({ pressed }) => [styles.iconButton, pressed && { transform: [{ scale: 0.95 }] }]}
    >
      <Icon name={icon} />
    </Pressable>
  );
}

export function Field({
  label,
  hint,
  ...input
}: { label: string; hint?: string } & Omit<TextInputProps, 'accessibilityLabel'>) {
  return (
    <View style={styles.field}>
      <Text style={styles.label}>{label}</Text>
      <TextInput
        accessibilityLabel={label}
        style={[styles.input, input.multiline && styles.multiline]}
        {...input}
      />
      {hint ? <Text style={styles.meta}>{hint}</Text> : null}
    </View>
  );
}

export function ErrorText({ children }: { children: ReactNode }) {
  return (
    <View style={styles.errorRow} accessibilityRole="alert">
      <Icon name="warn" size={18} color={colors.danger} />
      <Text style={styles.error}>{children}</Text>
    </View>
  );
}

export function Empty({ title, note }: { title: string; note?: string }) {
  return (
    <View style={styles.empty}>
      <Text style={styles.name}>{title}</Text>
      {note ? <Text style={styles.note}>{note}</Text> : null}
    </View>
  );
}

/** A choice of one among a few: segments on a sunken track, the chosen one filled. */
export function Choice<T extends string | number>({
  label,
  value,
  options,
  onChange,
}: {
  label?: string;
  value: T;
  options: { value: T; label: string }[];
  onChange: (value: T) => void;
}) {
  return (
    <View style={styles.field}>
      {label ? <Text style={styles.label}>{label}</Text> : null}
      <View style={styles.segments}>
        {options.map((o) => {
          const selected = o.value === value;
          return (
            <Pressable
              key={String(o.value)}
              accessibilityRole="button"
              accessibilityState={{ selected }}
              onPress={() => onChange(o.value)}
              hitSlop={{ top: (size.touch - size.segment) / 2, bottom: (size.touch - size.segment) / 2 }}
              style={[styles.segment, selected && styles.segmentSelected]}
            >
              <Text style={selected ? styles.segmentSelectedText : styles.segmentText}>{o.label}</Text>
            </Pressable>
          );
        })}
      </View>
    </View>
  );
}

const build = () => {
  const label = { fontSize: type.label.size, lineHeight: type.label.line, fontWeight: '600' as const };
  return StyleSheet.create({
    heading: { fontFamily: 'voice', fontSize: type.title.size, lineHeight: type.title.line, fontWeight: '500', color: colors.ink },
    subheading: { fontFamily: 'voice', fontSize: type.item.size, lineHeight: type.item.line, fontWeight: '500', color: colors.ink },
    display: { fontFamily: 'voice', fontSize: type.display.size, lineHeight: type.display.line, color: colors.ink },
    note: { fontFamily: 'voice', fontStyle: 'italic', fontSize: type.note.size, lineHeight: type.note.line, color: colors['ink-soft'] },
    label: { ...label, color: colors.ink },
    meta: { fontSize: type.meta.size, lineHeight: type.meta.line, fontWeight: '500', color: colors['ink-soft'] },
    muted: { color: colors['ink-soft'] },
    error: { color: colors.danger, flexShrink: 1, ...label },
    errorRow: { flexDirection: 'row', alignItems: 'center', gap: space.s2 },
    field: { gap: space.s2 },
    row: { flexDirection: 'row', flexWrap: 'wrap', gap: space.s2, alignItems: 'center' },
    input: {
      minHeight: size.control,
      borderWidth: 1.5,
      borderColor: colors.control,
      borderRadius: radius.small,
      backgroundColor: colors.surface,
      paddingHorizontal: space.s4,
      paddingVertical: space.s2,
    },
    multiline: { minHeight: size.control * 2, textAlignVertical: 'top', paddingTop: space.s3 },
    button: {
      minHeight: size.control,
      borderRadius: radius.pill,
      borderWidth: 1.5,
      borderColor: 'transparent',
      backgroundColor: colors.sunken,
      paddingHorizontal: space.s5,
      alignItems: 'center',
      justifyContent: 'center',
    },
    // A label that wraps stays centred in its pill (#308).
    buttonText: { color: colors.ink, fontWeight: '600', textAlign: 'center' },
    primary: { backgroundColor: colors.inverse },
    primaryText: { color: colors['on-inverse'] },
    outline: { backgroundColor: 'transparent', borderColor: colors.control },
    small: { minHeight: size['control-small'], paddingHorizontal: space.s4 },
    disabled: { backgroundColor: 'transparent', borderColor: colors.control, borderStyle: 'dashed' },
    iconButton: {
      width: size.control,
      height: size.control,
      borderRadius: radius.pill,
      backgroundColor: colors.surface,
      alignItems: 'center',
      justifyContent: 'center',
      boxShadow: colors.shadow,
    },
    empty: { gap: space.s1, paddingVertical: space.s3 },
    segments: {
      flexDirection: 'row',
      flexWrap: 'wrap',
      alignSelf: 'flex-start',
      gap: space.s1,
      padding: space.s1,
      borderRadius: radius.large - space.s2,
      backgroundColor: colors.sunken,
    },
    segment: { minHeight: size.segment, borderRadius: radius.pill, paddingHorizontal: space.s4, justifyContent: 'center' },
    segmentSelected: { backgroundColor: colors.inverse },
    segmentText: { ...label, color: colors['ink-soft'] },
    segmentSelectedText: { ...label, color: colors['on-inverse'] },
    chip: { minHeight: size.segment, borderRadius: radius.pill, paddingHorizontal: space.s4, justifyContent: 'center', backgroundColor: colors.sunken },
    chipSelected: { backgroundColor: colors.inverse },
    chipText: { ...label, color: colors['ink-soft'] },
    chipSelectedText: { ...label, color: colors['on-inverse'] },
    card: { borderRadius: radius.medium, backgroundColor: colors.surface, padding: space.s4, gap: space.s1, boxShadow: colors.shadow },
    sheet: { borderRadius: radius.large, backgroundColor: colors.surface, padding: space.s5, boxShadow: colors.shadow },
    sheetFlat: { boxShadow: 'none', borderWidth: 1, borderColor: colors.line },
    grow: { flex: 1 },
    name: { fontFamily: 'voice', fontSize: type.item.size - 2, lineHeight: type.item.line, fontWeight: '500', color: colors.ink },
  });
};

/** The styles in use; see [colors]. */
export const styles = {} as ReturnType<typeof build>;

/** Switches the palette. The app draws again from the top afterwards. */
export function applyScheme(scheme: Scheme): void {
  Object.assign(colors, paletteOf(scheme), { shadow: shadows[scheme] });
  alias();
  Object.assign(styles, build());
}

applyScheme('light');

export { Pressable } from 'react-native';
