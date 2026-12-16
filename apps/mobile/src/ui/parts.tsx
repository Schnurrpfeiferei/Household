// Parts of the Kiesel design that go beyond a button or a field: dialogs for
// creating, editing and confirming, the card of rows, the check row, the round
// control of a recurring task, and the small icon buttons of a card.

import { Children, Fragment, isValidElement, useState, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { Animated, Modal, Pressable, ScrollView, View } from 'react-native';

import tokens from './tokens.json';
import { plusDays, today } from '../features/text';
import { Appear, TickBox } from './design';
import { usePresence, useReducedMotion, useTick } from './motion';
import { Button, Card, ErrorText, Field, Icon, Text, colors, radius, size, space, styles } from './kit';

/** A dialog on a dimmed backdrop. `onClose` runs for the back button and a tap outside. */
export function Dialog({
  visible,
  title,
  error,
  onClose,
  children,
}: {
  visible: boolean;
  title: string;
  error?: string | null;
  onClose: () => void;
  children: ReactNode;
}) {
  // The backdrop fades and the card grows from just below its size (#189).
  const { mounted, progress } = usePresence(visible, useReducedMotion());
  return (
    <Modal visible={mounted} transparent animationType="none" onRequestClose={onClose} accessibilityViewIsModal>
      <Animated.View pointerEvents="none" style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0, backgroundColor: colors.scrim, opacity: progress.interpolate({ inputRange: [0, 1], outputRange: [0, 1], extrapolate: 'clamp' }) }} />
      <Pressable
        accessible={false}
        onPress={onClose}
        style={{ flex: 1, justifyContent: 'center', padding: space.s3 }}
      >
        <Animated.View
          style={{
            width: '100%',
            maxWidth: 512,
            maxHeight: '100%',
            alignSelf: 'center',
            opacity: progress.interpolate({ inputRange: [0, 0.6, 1], outputRange: [0, 1, 1], extrapolate: 'clamp' }),
            transform: [{ scale: progress.interpolate({ inputRange: [0, 1], outputRange: [0.94, 1] }) }, { translateY: progress.interpolate({ inputRange: [0, 1], outputRange: [16, 0] }) }],
          }}
        >
        <Pressable
          accessible={false}
          onPress={() => undefined}
          style={{
            width: '100%',
            maxHeight: '100%',
            borderRadius: radius.large,
            backgroundColor: colors.surface,
            boxShadow: colors.shadow,
            overflow: 'hidden',
          }}
        >
          <ScrollView contentContainerStyle={{ padding: space.s5, gap: space.s3 }} keyboardShouldPersistTaps="handled">
            <Text accessibilityRole="header" style={styles.subheading}>
              {title}
            </Text>
            {error ? <ErrorText>{error}</ErrorText> : null}
            {children}
          </ScrollView>
        </Pressable>
        </Animated.View>
      </Pressable>
    </Modal>
  );
}

/** A dialog that asks before something is deleted. */
export function Confirm({
  visible,
  title,
  note,
  confirm,
  cancel,
  onConfirm,
  onClose,
}: {
  visible: boolean;
  title: string;
  note: string;
  confirm: string;
  cancel: string;
  onConfirm: () => void;
  onClose: () => void;
}) {
  return (
    <Dialog visible={visible} title={title} onClose={onClose}>
      <Text style={styles.note}>{note}</Text>
      <View style={styles.row}>
        <DangerButton label={confirm} onPress={onConfirm} />
        <Button outline label={cancel} onPress={onClose} />
      </View>
    </Dialog>
  );
}

export function DangerButton({ label, onPress }: { label: string; onPress: () => void }) {
  return (
    <Pressable
      accessibilityRole="button"
      onPress={onPress}
      style={{
        minHeight: size.control,
        borderRadius: radius.pill,
        backgroundColor: colors.danger,
        paddingHorizontal: space.s5,
        alignItems: 'center',
        justifyContent: 'center',
      }}
    >
      <Text style={{ color: colors.paper, fontWeight: '600' }}>{label}</Text>
    </Pressable>
  );
}

/** One card that holds a list, its rows told apart by a thin line. */
export function RowsCard({ children }: { children: ReactNode }) {
  const rows = Children.toArray(children);
  return (
    // Rows bring their own height, so the card adds only a little room around them (#191).
    <View style={[styles.sheet, { paddingVertical: space.s2 }]}>
      {rows.map((row, i) => (
        // Keyed by the row's own key, so a row that moves keeps its place in the tree and can
        // glide to its new position instead of being drawn anew (#245).
        <Fragment key={isValidElement(row) && row.key != null ? row.key : i}>
          <View style={{ paddingVertical: space.s2, gap: space.s1 }}>{row}</View>
          {i < rows.length - 1 ? <View style={{ height: 1, backgroundColor: colors.line }} /> : null}
        </Fragment>
      ))}
    </View>
  );
}

/**
 * A card that says there is nothing here: an optional icon, a title and a note, centred on a
 * flat, outlined card (#198). The action that fills the list is the screen's bottom action.
 */
export function EmptyCard({ title, note, icon }: { title: string; note?: string; icon?: keyof typeof tokens.icons }) {
  return (
    <Appear>
    <View style={[styles.sheet, styles.sheetFlat, { alignItems: 'center', gap: space.s2, paddingVertical: space.s6, borderStyle: 'dashed', borderColor: colors.control, backgroundColor: 'transparent' }]}>
      {icon ? (
        <View style={{ width: 56, height: 56, borderRadius: 28, backgroundColor: colors.sunken, alignItems: 'center', justifyContent: 'center', marginBottom: space.s1 }}>
          <Icon name={icon} size={26} color={colors['ink-soft']} />
        </View>
      ) : null}
      <Text accessibilityRole="header" style={[styles.name, { textAlign: 'center' }]}>
        {title}
      </Text>
      {note ? <Text style={[styles.note, { textAlign: 'center', maxWidth: 300 }]}>{note}</Text> : null}
    </View>
    </Appear>
  );
}

/** A row that toggles: a box, what it is, and a line of details. */
export function CheckRow({
  checked,
  label,
  title,
  meta,
  late,
  onPress,
}: {
  checked: boolean;
  /** What a screen reader says: it starts with the title and says what pressing does. */
  label: string;
  title: string;
  meta?: string;
  late?: boolean;
  onPress: () => void;
}) {
  // The box fills in with a pop and the list glides into its new order (#245).
  const { fill, pop, press } = useTick(checked);
  return (
    <Pressable
      accessibilityRole="checkbox"
      accessibilityState={{ checked }}
      accessibilityLabel={label}
      onPress={() => press(onPress)}
      style={{ flexDirection: 'row', alignItems: 'center', flexWrap: 'wrap', gap: space.s3, minHeight: size.row - space.s4 }}
    >
      <TickBox fill={fill} pop={pop} size={space.s5} round={space.s2} border={1.5} open={colors.control} on={colors.inverse} tick={colors['on-inverse']} tickSize={16} />
      <Animated.View style={{ flex: 1, opacity: fill.interpolate({ inputRange: [0, 1], outputRange: [1, 0.7] }) }}>
        <Text style={checked ? { textDecorationLine: 'line-through', color: colors['ink-soft'] } : undefined}>{title}</Text>
      </Animated.View>
      {meta ? <Text style={[styles.meta, late && { color: colors.danger }]}>{meta}</Text> : null}
    </Pressable>
  );
}

/** The large round control of a recurring task: open, or filled with a tick once done. */
export function Round({ done, tone, label, onPress }: { done: boolean; tone: string; label: string; onPress: () => void }) {
  // Fills in with a pop, and the list glides into its new order (#245).
  const { fill, pop, press } = useTick(done);
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={label}
      onPress={() => press(onPress)}
      style={({ pressed }) => ({ transform: [{ scale: pressed ? 0.94 : 1 }] })}
    >
      <TickBox fill={fill} pop={pop} size={space.s7} round={space.s7 / 2} border={2} open={tone} on={tone} tick={colors.paper} tickSize={space.s5} />
    </Pressable>
  );
}

/** A round icon without a background, for a card's actions. */
export function IconAction({
  icon,
  label,
  danger,
  onPress,
}: {
  icon: 'edit' | 'trash' | 'tick';
  label: string;
  danger?: boolean;
  onPress: () => void;
}) {
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={label}
      onPress={onPress}
      style={{ width: size.control, height: size.control, borderRadius: radius.pill, alignItems: 'center', justifyContent: 'center' }}
    >
      <Icon name={icon} color={danger ? colors.danger : colors.ink} />
    </Pressable>
  );
}

/** A small coloured pill with the name of an area or kind. */
export function Chip({ label, tone, wash }: { label: string; tone: string; wash: string }) {
  return (
    <View style={{ alignSelf: 'flex-start', borderRadius: radius.pill, backgroundColor: wash, paddingHorizontal: space.s3, paddingVertical: space.s1 }}>
      <Text style={{ color: tone, fontWeight: '600', fontSize: 12.5, lineHeight: 17 }}>{label}</Text>
    </View>
  );
}

/** A thin bar, filled to `ratio` (0 to 1). `done` colours it as finished. */
export function ProgressBar({ ratio, done }: { ratio: number; done: boolean }) {
  return (
    <View style={{ height: 8, borderRadius: radius.pill, backgroundColor: colors.sunken, overflow: 'hidden' }}>
      <View style={{ width: `${Math.round(ratio * 100)}%`, height: 8, backgroundColor: done ? colors.money : colors.ink }} />
    </View>
  );
}

/**
 * A day, chosen with Today and Yesterday chips; "Other day" shows the typed field (#201).
 * `value` is a day as YYYY-MM-DD.
 */
export function DayField({ label, value, onChange }: { label: string; value: string; onChange: (day: string) => void }) {
  const { t } = useTranslation();
  const now = today();
  const yesterday = plusDays(now, -1);
  const [other, setOther] = useState(value !== now && value !== yesterday);
  const chosen = other ? 'other' : value === yesterday ? 'yesterday' : 'today';
  const chip = (key: 'today' | 'yesterday' | 'other', text: string, pick: () => void) => {
    const selected = chosen === key;
    return (
      <Pressable
        key={key}
        accessibilityRole="button"
        accessibilityState={{ selected }}
        onPress={pick}
        hitSlop={{ top: 6, bottom: 6 }}
        style={({ pressed }) => [styles.chip, { minHeight: 36 }, selected && styles.chipSelected, pressed && { transform: [{ scale: 0.96 }] }]}
      >
        <Text style={selected ? styles.chipSelectedText : styles.chipText}>{text}</Text>
      </Pressable>
    );
  };
  return (
    <View style={styles.field}>
      <Text style={styles.label}>{label}</Text>
      <View style={styles.row}>
        {chip('today', t('day-today'), () => {
          setOther(false);
          onChange(now);
        })}
        {chip('yesterday', t('day-yesterday'), () => {
          setOther(false);
          onChange(yesterday);
        })}
        {chip('other', t('day-other'), () => setOther(true))}
      </View>
      {other ? <Field label={t('day-other-field')} hint={t('day-other-hint')} value={value} autoCapitalize="none" autoFocus onChangeText={onChange} /> : null}
    </View>
  );
}
