// The few building blocks every screen uses. Colours keep 4.5:1 contrast for
// text and 3:1 for controls; state is never shown by colour alone.

import { type ReactNode } from 'react';
import {
  Pressable,
  StyleSheet,
  Text as NativeText,
  TextInput as NativeTextInput,
  View,
  type TextInputProps,
  type TextProps,
} from 'react-native';

const palettes = {
  light: {
    background: '#ffffff',
    text: '#1a1a1a',
    muted: '#595959',
    primary: '#0b57d0',
    onPrimary: '#ffffff',
    border: '#767676',
    error: '#b00020',
    surface: '#f3f5f9',
  },
  dark: {
    background: '#121212',
    text: '#f2f2f2',
    muted: '#b8b8b8',
    primary: '#8ab4f8',
    onPrimary: '#0b0b0b',
    border: '#8a8a8a',
    error: '#ff8a80',
    surface: '#1f1f1f',
  },
};

export type Scheme = keyof typeof palettes;

/** The colours in use. Filled in place by [applyScheme], so screens read them when they draw. */
export const colors: (typeof palettes)['light'] = { ...palettes.light };

/** Text in the colour of the current scheme. */
export function Text({ style, ...rest }: TextProps) {
  return <NativeText style={[{ color: colors.text }, style]} {...rest} />;
}

/** A text field in the colours of the current scheme. */
export function TextInput({ style, ...rest }: TextInputProps) {
  return (
    <NativeTextInput
      placeholderTextColor={colors.muted}
      style={[{ color: colors.text }, style]}
      {...rest}
    />
  );
}

export function Heading({ children, small }: { children: ReactNode; small?: boolean }) {
  return (
    <Text accessibilityRole="header" style={small ? styles.subheading : styles.heading}>
      {children}
    </Text>
  );
}

export function Button({
  label,
  a11y,
  onPress,
  primary,
  disabled,
}: {
  label: string;
  /** What a screen reader says. It starts with the visible label. */
  a11y?: string;
  onPress: () => void;
  primary?: boolean;
  disabled?: boolean;
}) {
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={a11y ?? label}
      accessibilityState={{ disabled: !!disabled }}
      disabled={disabled}
      onPress={onPress}
      style={[styles.button, primary && styles.primary, disabled && styles.disabled]}
    >
      <Text style={primary ? styles.primaryText : styles.buttonText}>{label}</Text>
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
      <Text>{label}</Text>
      <TextInput
        accessibilityLabel={label}
        style={[styles.input, input.multiline && styles.multiline]}
        {...input}
      />
      {hint ? <Text style={styles.muted}>{hint}</Text> : null}
    </View>
  );
}

export function ErrorText({ children }: { children: ReactNode }) {
  return (
    <Text accessibilityRole="alert" style={styles.error}>
      {children}
    </Text>
  );
}

export function Empty({ title, note }: { title: string; note?: string }) {
  return (
    <View style={styles.empty}>
      <Heading small>{title}</Heading>
      {note ? <Text style={styles.muted}>{note}</Text> : null}
    </View>
  );
}

/** A choice of one among a few, drawn as buttons that say which is chosen. */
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
      {label ? <Text>{label}</Text> : null}
      <View style={styles.row}>
        {options.map((o) => {
          const selected = o.value === value;
          return (
            <Pressable
              key={String(o.value)}
              accessibilityRole="button"
              accessibilityState={{ selected }}
              onPress={() => onChange(o.value)}
              style={[styles.chip, selected && styles.chipSelected]}
            >
              <Text style={selected ? styles.chipSelectedText : styles.chipText}>{o.label}</Text>
            </Pressable>
          );
        })}
      </View>
    </View>
  );
}

const build = () => StyleSheet.create({
  heading: { fontSize: 22, fontWeight: '600', color: colors.text },
  subheading: { fontSize: 17, fontWeight: '600', color: colors.text },
  muted: { color: colors.muted },
  error: { color: colors.error },
  field: { gap: 4 },
  row: { flexDirection: 'row', flexWrap: 'wrap', gap: 8, alignItems: 'center' },
  input: { borderWidth: 1, borderColor: colors.border, borderRadius: 8, padding: 10, fontSize: 16 },
  multiline: { minHeight: 96, textAlignVertical: 'top' },
  button: {
    borderRadius: 8,
    borderWidth: 1,
    borderColor: colors.primary,
    paddingHorizontal: 12,
    paddingVertical: 8,
  },
  buttonText: { color: colors.primary },
  primary: { backgroundColor: colors.primary },
  primaryText: { color: colors.onPrimary, fontWeight: '600' },
  disabled: { opacity: 0.5 },
  empty: { gap: 4, paddingVertical: 12 },
  chip: { borderRadius: 16, borderWidth: 1, borderColor: colors.primary, paddingHorizontal: 12, paddingVertical: 6 },
  chipSelected: { backgroundColor: colors.primary },
  chipText: { color: colors.primary },
  chipSelectedText: { color: colors.onPrimary, fontWeight: '600' },
  card: { borderRadius: 8, backgroundColor: colors.surface, padding: 12, gap: 4 },
  grow: { flex: 1 },
  name: { fontSize: 16, fontWeight: '600', color: colors.text },
});

/** The styles in use; see [colors]. */
export const styles = {} as ReturnType<typeof build>;

/** Switches the palette. The app draws again from the top afterwards. */
export function applyScheme(scheme: Scheme): void {
  Object.assign(colors, palettes[scheme]);
  Object.assign(styles, build());
}

applyScheme('light');

export { Pressable } from 'react-native';
