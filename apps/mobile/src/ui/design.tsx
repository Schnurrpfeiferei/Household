// The building blocks of the redesign (#142, #150): the bottom tab bar with its
// centre Add button, the bottom sheet, timeline rows, chip filters, empty
// states, the toast with undo, the floating action button, bottom actions, list
// rows and the space chip. They sit on kit.tsx and its tokens; every one has a
// screen-reader label and role, a touch size of at least 48 points, no fixed
// height around text (so large text grows instead of being cut), and no
// movement when the system asks to reduce motion.

import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from 'react';
import Svg, { Defs, LinearGradient, Rect, Stop } from 'react-native-svg';
import { Animated, KeyboardAvoidingView, Modal, PanResponder, Platform, Pressable, ScrollView, View } from 'react-native';

import type { Space } from '../offline/collection';
import tokens from './tokens.json';
import { Icon, Text, colors, radius, size, space, styles } from './kit';
import { duration, ease, motion, usePresence, useReducedMotion, useTick } from './motion';
import { dragCloses } from './drag';

type IconName = keyof typeof tokens.icons;
const TOUCH = size.touch;

// ---------------------------------------------------------------- tick box

/**
 * A tick box whose fill and tick grow in, and shrink away, instead of switching at once (#245).
 * `fill` and `pop` come from `useTick`; the open box keeps its outline under the fill.
 */
export function TickBox({
  fill,
  pop,
  size: side,
  round,
  border,
  open,
  on,
  tick,
  tickSize,
}: {
  fill: Animated.Value;
  pop: Animated.Value;
  size: number;
  round: number;
  border: number;
  open: string;
  on: string;
  tick: string;
  tickSize: number;
}) {
  return (
    <Animated.View style={{ width: side, height: side, borderRadius: round, borderWidth: border, borderColor: open, alignItems: 'center', justifyContent: 'center', transform: [{ scale: pop }] }}>
      <Animated.View
        style={{
          position: 'absolute',
          top: -border,
          left: -border,
          right: -border,
          bottom: -border,
          borderRadius: round,
          backgroundColor: on,
          alignItems: 'center',
          justifyContent: 'center',
          opacity: fill,
          transform: [{ scale: fill.interpolate({ inputRange: [0, 1], outputRange: [0.5, 1] }) }],
        }}
      >
        <Animated.View style={{ transform: [{ scale: fill.interpolate({ inputRange: [0, 0.4, 1], outputRange: [0, 0.4, 1] }) }] }}>
          <Icon name="tick" size={tickSize} color={tick} />
        </Animated.View>
      </Animated.View>
    </Animated.View>
  );
}

// ---------------------------------------------------------------- appear

// Things that mount together rise in one after another: each joins the current burst.
let burst = { at: 0, n: 0 };
const nextDelay = () => {
  const now = Date.now();
  if (now - burst.at > 250) burst = { at: now, n: 0 };
  return Math.min(burst.n++, 8) * 45;
};

/**
 * Fades and rises its content into place when it first appears; things that appear together
 * follow one another by 45 ms (#202). Nothing moves with reduced motion.
 */
export function Appear({ children, style }: { children: ReactNode; style?: object }) {
  const reduced = useReducedMotion();
  const t = useRef(new Animated.Value(0)).current;
  useEffect(() => {
    if (reduced) return t.setValue(1);
    Animated.timing(t, { toValue: 1, duration: motion.sheet + 80, delay: nextDelay(), easing: ease, useNativeDriver: true }).start();
  }, []); // eslint-disable-line react-hooks/exhaustive-deps
  return (
    <Animated.View style={[style, { opacity: reduced ? 1 : t, transform: [{ translateY: reduced ? 0 : t.interpolate({ inputRange: [0, 1], outputRange: [14, 0] }) }] }]}>{children}</Animated.View>
  );
}

// ---------------------------------------------------------------- spaces

/** The colour of a space: ink for the personal space, one of six for households. */
export function spaceTone(s: Space): { tone: string; wash: string } {
  if (s.kind === 'personal') return { tone: colors.ink, wash: colors.sunken };
  const n = (((s.id - 1) % 6) + 6) % 6 + 1;
  const key = `space-${n}` as 'space-1';
  return { tone: colors[key], wash: colors[`${key}-wash` as 'space-1-wash'] };
}

/** A small pill with a dot in the space's colour and its name. */
export function SpaceChip({ name, space: s, compact }: { name: string; space: Space; compact?: boolean }) {
  const { tone, wash } = spaceTone(s);
  return (
    <View
      accessibilityRole="text"
      accessibilityLabel={name}
      style={{ flexDirection: 'row', alignItems: 'center', gap: space.s1, alignSelf: 'flex-start', borderRadius: radius.pill, backgroundColor: wash, paddingHorizontal: compact ? space.s2 : space.s3, paddingVertical: 2 }}
    >
      <View style={{ width: 8, height: 8, borderRadius: 4, backgroundColor: tone }} />
      <Text numberOfLines={1} style={{ color: tone, fontWeight: '600', fontSize: 12.5, lineHeight: 17, maxWidth: 160 }}>
        {name}
      </Text>
    </View>
  );
}

// ---------------------------------------------------------------- tab bar

export interface Tab {
  key: string;
  icon: IconName;
  label: string;
  /** A small dot that says something new is there. */
  dot?: boolean;
}

/**
 * The bottom tab bar: up to four tabs with the raised Add button in the
 * middle. Labels sit under the icons, so a tab is never only an icon.
 */
export function TabBar({
  tabs,
  current,
  onTab,
  onAdd,
  addLabel,
  label,
}: {
  tabs: Tab[];
  current: string;
  onTab: (key: string) => void;
  onAdd: () => void;
  addLabel: string;
  label: string;
}) {
  const half = Math.ceil(tabs.length / 2);
  const tab = (t: Tab) => {
    const selected = t.key === current;
    return <TabButton key={t.key} t={t} selected={selected} onTab={onTab} />;
  };
  return (
    <View
      accessibilityRole="tablist"
      accessibilityLabel={label}
      style={{
        flexDirection: 'row',
        alignItems: 'center',
        paddingHorizontal: space.s2,
        paddingTop: space.s1,
        paddingBottom: space.s2,
        backgroundColor: colors.surface,
        borderTopWidth: 1,
        borderTopColor: colors.line,
      }}
    >
      {tabs.slice(0, half).map(tab)}
      <View style={{ flex: 1, alignItems: 'center' }}>
        <AddButton label={addLabel} onPress={onAdd} />
      </View>
      {tabs.slice(half).map(tab)}
    </View>
  );
}

/** The raised round Add button: it dips when pressed and springs back (#189). */
function AddButton({ label, onPress }: { label: string; onPress: () => void }) {
  const reduced = useReducedMotion();
  const scale = useRef(new Animated.Value(1)).current;
  const to = (v: number) => (reduced ? scale.setValue(1) : Animated.spring(scale, { toValue: v, useNativeDriver: true, speed: 40, bounciness: v === 1 ? 10 : 0 }).start());
  return (
    <Pressable accessibilityRole="button" accessibilityLabel={label} onPress={onPress} onPressIn={() => to(0.9)} onPressOut={() => to(1)} style={{ marginTop: -space.s5 }}>
      <Animated.View
        style={{
          width: size['add-button'],
          height: size['add-button'],
          borderRadius: radius.pill,
          backgroundColor: colors.inverse,
          alignItems: 'center',
          justifyContent: 'center',
          boxShadow: colors.shadow,
          transform: [{ scale }],
        }}
      >
        <Icon name="plus" size={28} color={colors['on-inverse']} />
      </Animated.View>
    </Pressable>
  );
}

/** One tab: the chosen one lifts its icon a little and grows its bar (#189). */
function TabButton({ t, selected, onTab }: { t: Tab; selected: boolean; onTab: (key: string) => void }) {
  const reduced = useReducedMotion();
  const on = useRef(new Animated.Value(selected ? 1 : 0)).current;
  useEffect(() => {
    if (reduced) return on.setValue(selected ? 1 : 0);
    Animated.spring(on, { toValue: selected ? 1 : 0, useNativeDriver: true, speed: 18, bounciness: selected ? 8 : 0 }).start();
  }, [selected, reduced, on]);
  return (
      <Pressable
        key={t.key}
        accessibilityRole="tab"
        accessibilityLabel={t.dot ? `${t.label} •` : t.label}
        accessibilityState={{ selected }}
        onPress={() => onTab(t.key)}
        style={{ flex: 1, minHeight: TOUCH, minWidth: TOUCH, alignItems: 'center', justifyContent: 'center', gap: 2, paddingVertical: space.s1 }}
      >
        <Animated.View style={{ transform: [{ translateY: on.interpolate({ inputRange: [0, 1], outputRange: [0, -2] }) }, { scale: on.interpolate({ inputRange: [0, 1], outputRange: [1, 1.08] }) }] }}>
          <Icon name={t.icon} size={size['nav-icon']} color={selected ? colors.ink : colors['ink-soft']} />
          {t.dot ? <View style={{ position: 'absolute', top: -2, right: -4, width: 9, height: 9, borderRadius: 5, backgroundColor: colors.danger, borderWidth: 1.5, borderColor: colors.surface }} /> : null}
        </Animated.View>
        <Text style={{ fontSize: 11.5, lineHeight: 15, fontWeight: selected ? '700' : '500', color: selected ? colors.ink : colors['ink-soft'] }}>{t.label}</Text>
        <Animated.View style={{ width: 18, height: 3, borderRadius: 2, backgroundColor: colors.ink, opacity: on, transform: [{ scaleX: on }] }} />
      </Pressable>
  );
}


// ---------------------------------------------------------------- bottom sheet

/**
 * A sheet that rises from the bottom over a dim backdrop. The footer (the save
 * button) stays above the keyboard. `onClose` runs for back, a tap outside,
 * the close button and a drag down on the handle or title bar (#243).
 */
export function BottomSheet({
  visible,
  title,
  onClose,
  closeLabel,
  children,
  footer,
  error,
}: {
  visible: boolean;
  title: string;
  onClose: () => void;
  closeLabel: string;
  children: ReactNode;
  footer?: ReactNode;
  error?: string | null;
}) {
  const reduced = useReducedMotion();
  // The backdrop fades while the sheet rises on a soft spring; closing plays it backwards (#189).
  const { mounted, progress } = usePresence(visible, reduced);
  const drag = useSheetDrag(visible, reduced, onClose);
  // The backdrop lightens as the sheet is pulled down, so letting go reads as closing.
  const dim = Animated.multiply(
    progress.interpolate({ inputRange: [0, 1], outputRange: [0, 1], extrapolate: 'clamp' }),
    drag.offset.interpolate({ inputRange: [0, 400], outputRange: [1, 0.3], extrapolate: 'clamp' }),
  );
  return (
    <Modal visible={mounted} transparent animationType="none" onRequestClose={onClose} accessibilityViewIsModal>
      <KeyboardAvoidingView behavior={Platform.OS === 'ios' ? 'padding' : undefined} style={{ flex: 1 }}>
        <Animated.View pointerEvents="none" style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0, backgroundColor: colors.scrim, opacity: dim }} />
        <Pressable accessible={false} onPress={onClose} style={{ flex: 1, justifyContent: 'flex-end' }}>
          <Animated.View
            style={{
              width: '100%',
              maxWidth: 640,
              maxHeight: '92%',
              alignSelf: 'center',
              transform: [{ translateY: Animated.add(progress.interpolate({ inputRange: [0, 1], outputRange: [480, 0] }), drag.offset) }],
            }}
            onLayout={(e) => drag.measure(e.nativeEvent.layout.height)}
          >
          <Pressable
            accessible={false}
            onPress={() => undefined}
            style={{
              width: '100%',
              maxHeight: '100%',
              borderTopLeftRadius: radius.large,
              borderTopRightRadius: radius.large,
              backgroundColor: colors.surface,
              boxShadow: colors.shadow,
              overflow: 'hidden',
            }}
          >
            <View {...drag.handlers}>
            <View style={{ alignItems: 'center', paddingTop: space.s2 }}>
              <View style={{ width: 40, height: 5, borderRadius: 3, backgroundColor: colors.line }} />
            </View>
            <View style={{ flexDirection: 'row', alignItems: 'center', paddingHorizontal: space.s5, paddingTop: space.s2, gap: space.s3 }}>
              <Text accessibilityRole="header" style={[styles.subheading, { flex: 1 }]}>
                {title}
              </Text>
              <Pressable accessibilityRole="button" accessibilityLabel={closeLabel} onPress={onClose} style={{ width: TOUCH, height: TOUCH, alignItems: 'center', justifyContent: 'center' }}>
                <Icon name="close" />
              </Pressable>
            </View>
            </View>
            <ScrollView contentContainerStyle={{ padding: space.s5, paddingTop: space.s2, gap: space.s3 }} keyboardShouldPersistTaps="handled">
              {error ? (
                <View accessibilityRole="alert" style={{ flexDirection: 'row', gap: space.s2, alignItems: 'center' }}>
                  <Icon name="warn" size={18} color={colors.danger} />
                  <Text style={[styles.error]}>{error}</Text>
                </View>
              ) : null}
              {children}
            </ScrollView>
            {footer ? <View style={{ padding: space.s4, paddingTop: space.s2, borderTopWidth: 1, borderTopColor: colors.line, gap: space.s2 }}>{footer}</View> : null}
          </Pressable>
          </Animated.View>
        </Pressable>
      </KeyboardAvoidingView>
    </Modal>
  );
}

/**
 * Lets the handle and title bar of a sheet pull it down. `offset` follows the finger (never
 * up); letting go far enough or with a flick closes the sheet, otherwise it springs back.
 */
function useSheetDrag(visible: boolean, reduced: boolean, onClose: () => void) {
  const offset = useRef(new Animated.Value(0)).current;
  const height = useRef(480);
  const close = useRef(onClose);
  close.current = onClose;
  const still = useRef(reduced);
  still.current = reduced;
  // A sheet that opens again starts where it belongs, not where the last drag let it go.
  useEffect(() => {
    if (visible) offset.setValue(0);
  }, [visible, offset]);
  const back = () => {
    if (still.current) return offset.setValue(0);
    Animated.spring(offset, { toValue: 0, useNativeDriver: true, damping: 22, stiffness: 260 }).start();
  };
  const responder = useRef(
    PanResponder.create({
      // The bar takes the touch from the start, since the sheet's body would otherwise hold it;
      // the close button sits deeper, so a tap on it still reaches it.
      onStartShouldSetPanResponder: () => true,
      // On the web a press would move focus out of the sheet (or start a text selection), and
      // either ends the drag at once; keeping the press to itself avoids both.
      onPanResponderGrant: (e) => {
        if (Platform.OS === 'web') e.preventDefault();
      },
      onMoveShouldSetPanResponder: (_e, g) => g.dy > 6 && Math.abs(g.dy) > Math.abs(g.dx),
      onPanResponderTerminationRequest: () => false,
      onPanResponderMove: (_e, g) => offset.setValue(Math.max(0, g.dy)),
      onPanResponderRelease: (_e, g) => (dragCloses(g.dy, g.vy, height.current) ? close.current() : back()),
      onPanResponderTerminate: () => back(),
    }),
  ).current;
  return { offset, handlers: responder.panHandlers, measure: (h: number) => (height.current = h) };
}

// ---------------------------------------------------------------- timeline row

export type RowKind = 'task' | 'routine' | 'meal' | 'bill' | 'event';

const KIND_ICON: Record<RowKind, IconName> = { task: 'tasks', routine: 'routine', meal: 'cook', bill: 'bill', event: 'calendar' };
const KIND_TONE: Record<RowKind, 'home' | 'recipes' | 'money' | 'world' | 'cooking'> = { task: 'home', routine: 'world', meal: 'recipes', bill: 'money', event: 'cooking' };

/**
 * One item on the day line: a round tick, the kind's icon in its colour, time,
 * title, a line of details and an optional action button (Start, Cook, Pay).
 */
export function TimelineRow({
  kind,
  time,
  title,
  meta,
  done,
  late,
  tickLabel,
  onTick,
  action,
  chip,
  onPress,
  onLongPress,
}: {
  kind: RowKind;
  time?: string | null;
  title: string;
  meta?: string | null;
  done?: boolean;
  late?: boolean;
  /** What a screen reader says for the tick; no tick without `onTick`. */
  tickLabel?: string;
  onTick?: () => void;
  action?: { label: string; a11y?: string; onPress: () => void };
  chip?: ReactNode;
  onPress?: () => void;
  onLongPress?: () => void;
}) {
  const tone = colors[KIND_TONE[kind]];
  const wash = colors[`${KIND_TONE[kind]}-wash` as 'home-wash'];
  // The tick fills in with a pop, the list glides into its new order, and a done row settles
  // into its quieter look instead of switching at once (#202, #245).
  const { fill: faded, pop, press } = useTick(!!done);
  const tick = () => press(() => onTick?.());
  return (
    <Appear style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3, minHeight: TOUCH + space.s2, paddingVertical: space.s1 }}>
      {onTick ? (
        <Pressable accessibilityRole="checkbox" accessibilityLabel={tickLabel ?? title} accessibilityState={{ checked: !!done }} onPress={tick} hitSlop={4} style={{ width: TOUCH, height: TOUCH, alignItems: 'center', justifyContent: 'center' }}>
          <TickBox fill={faded} pop={pop} size={28} round={14} border={2} open={colors.control} on={colors.inverse} tick={colors['on-inverse']} tickSize={16} />
        </Pressable>
      ) : (
        <View style={{ width: TOUCH, height: TOUCH, alignItems: 'center', justifyContent: 'center' }}>
          <View style={{ width: 32, height: 32, borderRadius: 16, backgroundColor: wash, alignItems: 'center', justifyContent: 'center' }}>
            <Icon name={KIND_ICON[kind]} size={18} color={tone} />
          </View>
        </View>
      )}
      <Pressable
        accessibilityRole={onPress ? 'button' : undefined}
        accessible={!!onPress}
        onPress={onPress}
        onLongPress={onLongPress}
        delayLongPress={350}
        style={{ flex: 1, gap: 2, minHeight: TOUCH, justifyContent: 'center' }}
      >
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s2, flexWrap: 'wrap' }}>
          {onTick ? <Icon name={KIND_ICON[kind]} size={16} color={tone} /> : null}
          {time ? <Text style={[styles.meta, { color: late ? colors.danger : colors['ink-soft'] }]}>{time}</Text> : null}
          {chip}
        </View>
        <Animated.View style={{ opacity: faded.interpolate({ inputRange: [0, 1], outputRange: [1, 0.7] }) }}>
          <Text style={[{ fontSize: 16, lineHeight: 22 }, done && { textDecorationLine: 'line-through', color: colors['ink-soft'] }]}>{title}</Text>
        </Animated.View>
        {meta ? <Text style={[styles.meta, late && { color: colors.danger }]}>{meta}</Text> : null}
      </Pressable>
      {action ? (
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={action.a11y ?? action.label}
          onPress={action.onPress}
          style={({ pressed }) => ({ minHeight: TOUCH, minWidth: TOUCH, paddingHorizontal: space.s4, borderRadius: radius.pill, backgroundColor: wash, alignItems: 'center', justifyContent: 'center', transform: [{ scale: pressed ? 0.96 : 1 }] })}
        >
          <Text style={{ color: tone, fontWeight: '700', fontSize: 14 }}>{action.label}</Text>
        </Pressable>
      ) : null}
    </Appear>
  );
}

// ---------------------------------------------------------------- chip filter

/** A row of chips that filters a list; one is chosen. Scrolls sideways when long. */
export function ChipFilter<T extends string>({ label, options, value, onChange }: { label: string; options: { value: T; label: string }[]; value: T; onChange: (value: T) => void }) {
  return (
    <ScrollView horizontal showsHorizontalScrollIndicator={false} accessibilityLabel={label} contentContainerStyle={{ gap: space.s2, paddingVertical: space.s1 }}>
      {options.map((o) => {
        const selected = o.value === value;
        return (
          <Pressable
            key={o.value}
            accessibilityRole="button"
            accessibilityState={{ selected }}
            onPress={() => onChange(o.value)}
            hitSlop={{ top: 6, bottom: 6 }}
            style={[styles.chip, { minHeight: 36 }, selected && styles.chipSelected]}
          >
            <Text style={selected ? styles.chipSelectedText : styles.chipText}>{o.label}</Text>
          </Pressable>
        );
      })}
    </ScrollView>
  );
}

// ---------------------------------------------------------------- empty state

/** Nothing here yet: a title, a short note and at most one suggested action. */
export function EmptyState({ icon, title, note, action }: { icon?: IconName; title: string; note?: string; action?: { label: string; onPress: () => void } }) {
  return (
    <View style={{ alignItems: 'center', gap: space.s2, paddingVertical: space.s6, paddingHorizontal: space.s4 }}>
      {icon ? (
        <View style={{ width: 56, height: 56, borderRadius: 28, backgroundColor: colors.sunken, alignItems: 'center', justifyContent: 'center' }}>
          <Icon name={icon} size={26} color={colors['ink-soft']} />
        </View>
      ) : null}
      <Text accessibilityRole="header" style={[styles.name, { textAlign: 'center' }]}>
        {title}
      </Text>
      {note ? <Text style={[styles.note, { textAlign: 'center' }]}>{note}</Text> : null}
      {action ? (
        <Pressable accessibilityRole="button" onPress={action.onPress} style={[styles.button, styles.primary, { marginTop: space.s2, minHeight: TOUCH }]}>
          <Text style={[styles.buttonText, styles.primaryText]}>{action.label}</Text>
        </Pressable>
      ) : null}
    </View>
  );
}

// ---------------------------------------------------------------- toast with undo

interface ToastMessage {
  message: string;
  undo?: { label: string; onPress: () => void };
}

const ToastContext = createContext<(t: ToastMessage) => void>(() => undefined);

/** Shows short messages at the bottom, above the tab bar, each with an optional Undo. */
export function ToastProvider({ children, bottom = 96 }: { children: ReactNode; bottom?: number }) {
  const [toast, setToast] = useState<ToastMessage | null>(null);
  const reduced = useReducedMotion();
  const shown = useRef(new Animated.Value(0)).current;
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);

  const hide = useCallback(() => {
    if (timer.current) clearTimeout(timer.current);
    Animated.timing(shown, { toValue: 0, duration: duration(motion.press, reduced), useNativeDriver: true }).start(() => setToast(null));
  }, [shown, reduced]);

  const show = useCallback(
    (next: ToastMessage) => {
      if (timer.current) clearTimeout(timer.current);
      setToast(next);
      shown.setValue(reduced ? 1 : 0);
      Animated.timing(shown, { toValue: 1, duration: duration(motion.press, reduced), useNativeDriver: true }).start();
      timer.current = setTimeout(hide, motion.toast);
    },
    [shown, reduced, hide],
  );
  useEffect(() => () => {
    if (timer.current) clearTimeout(timer.current);
  }, []);

  return (
    <ToastContext.Provider value={show}>
      {children}
      {toast ? (
        <Animated.View
          pointerEvents="box-none"
          style={{
            position: 'absolute',
            left: space.s4,
            right: space.s4,
            bottom,
            alignItems: 'center',
            opacity: shown,
            transform: [{ translateY: shown.interpolate({ inputRange: [0, 1], outputRange: [reduced ? 0 : 16, 0] }) }],
          }}
        >
          <View
            accessibilityRole="alert"
            accessibilityLiveRegion="polite"
            style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3, maxWidth: 560, width: '100%', paddingLeft: space.s4, paddingRight: space.s1, paddingVertical: space.s1, borderRadius: radius.medium, backgroundColor: colors.inverse, boxShadow: colors.shadow }}
          >
            <Text style={{ flex: 1, color: colors['on-inverse'], paddingVertical: space.s2 }}>{toast.message}</Text>
            {toast.undo ? (
              <Pressable
                accessibilityRole="button"
                accessibilityLabel={toast.undo.label}
                onPress={() => {
                  toast.undo?.onPress();
                  hide();
                }}
                style={{ minHeight: TOUCH, minWidth: TOUCH, paddingHorizontal: space.s3, flexDirection: 'row', alignItems: 'center', gap: space.s1 }}
              >
                <Icon name="undo" size={18} color={colors['on-inverse']} />
                <Text style={{ color: colors['on-inverse'], fontWeight: '700' }}>{toast.undo.label}</Text>
              </Pressable>
            ) : null}
          </View>
        </Animated.View>
      ) : null}
    </ToastContext.Provider>
  );
}

/** Shows a toast: `toast({ message, undo })`. */
export const useToast = () => useContext(ToastContext);

// ---------------------------------------------------------------- floating action button

/** A round button that floats at the bottom right, for a screen's one main action. */
export function Fab({ icon = 'plus', label, onPress, bottom = space.s4 }: { icon?: IconName; label: string; onPress: () => void; bottom?: number }) {
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={label}
      onPress={onPress}
      style={({ pressed }) => ({
        position: 'absolute',
        right: space.s4,
        bottom,
        width: 56,
        height: 56,
        borderRadius: radius.pill,
        backgroundColor: colors.inverse,
        alignItems: 'center',
        justifyContent: 'center',
        boxShadow: colors.shadow,
        transform: [{ scale: pressed ? 0.95 : 1 }],
      })}
    >
      <Icon name={icon} size={26} color={colors['on-inverse']} />
    </Pressable>
  );
}

// ---------------------------------------------------------------- bottom actions

export interface BottomAction {
  key: string;
  label: string;
  icon?: IconName;
  onPress: () => void;
  primary?: boolean;
}

/**
 * A soft fade from transparent to the paper colour just above a bar at the bottom, so content
 * that scrolls under the bar looks scrolled, not cut off (#191).
 */
export function EdgeFade({ height = space.s5 }: { height?: number }) {
  return (
    <View pointerEvents="none" style={{ position: 'absolute', left: 0, right: 0, top: -height, height }}>
      <Svg width="100%" height="100%" preserveAspectRatio="none">
        <Defs>
          <LinearGradient id="edge-fade" x1="0" y1="0" x2="0" y2="1">
            <Stop offset="0" stopColor={colors.paper} stopOpacity={0} />
            <Stop offset="1" stopColor={colors.paper} stopOpacity={1} />
          </LinearGradient>
        </Defs>
        <Rect x="0" y="0" width="100%" height="100%" fill="url(#edge-fade)" />
      </Svg>
    </View>
  );
}

/** A screen's main actions in a row at the bottom, above the tab bar. One may be primary. */
export function BottomActions({ actions }: { actions: BottomAction[] }) {
  return (
    <View style={{ flexDirection: 'row', gap: space.s2, paddingHorizontal: space.s4, paddingTop: space.s2, paddingBottom: space.s5, backgroundColor: colors.paper }}>
      <EdgeFade />
      {actions.map((a) => (
        <Pressable
          key={a.key}
          accessibilityRole="button"
          accessibilityLabel={a.label}
          onPress={a.onPress}
          style={({ pressed }) => ({
            flex: 1,
            minHeight: TOUCH,
            borderRadius: radius.pill,
            flexDirection: 'row',
            alignItems: 'center',
            justifyContent: 'center',
            gap: space.s2,
            paddingHorizontal: space.s2,
            backgroundColor: a.primary ? colors.inverse : colors.surface,
            borderWidth: a.primary ? 0 : 1.5,
            borderColor: colors.control,
            transform: [{ scale: pressed ? 0.97 : 1 }],
          })}
        >
          {a.icon ? <Icon name={a.icon} size={18} color={a.primary ? colors['on-inverse'] : colors.ink} /> : null}
          <Text numberOfLines={2} style={{ fontWeight: '600', textAlign: 'center', flexShrink: 1, color: a.primary ? colors['on-inverse'] : colors.ink }}>
            {a.label}
          </Text>
        </Pressable>
      ))}
    </View>
  );
}

// ---------------------------------------------------------------- list rows and cards

/** A row that opens something: icon, title, a line of details and a chevron. */
export function ListRow({ icon, title, meta, onPress, tone, right }: { icon?: IconName; title: string; meta?: string | null; onPress: () => void; tone?: string; right?: ReactNode }) {
  return (
    <Pressable accessibilityRole="button" accessibilityLabel={meta ? `${title}, ${meta}` : title} onPress={onPress} style={({ pressed }) => ({ flexDirection: 'row', alignItems: 'center', gap: space.s3, minHeight: TOUCH + space.s2, paddingVertical: space.s2, opacity: pressed ? 0.7 : 1 })}>
      {icon ? <Icon name={icon} color={tone ?? colors.ink} /> : null}
      <View style={{ flex: 1, gap: 2 }}>
        <Text style={{ fontSize: 16, lineHeight: 22, fontWeight: '500' }}>{title}</Text>
        {meta ? <Text style={styles.meta}>{meta}</Text> : null}
      </View>
      {right}
      <Icon name="chevron" size={18} color={colors['ink-soft']} />
    </Pressable>
  );
}

/** A card that opens its own screen: a title, a big value, up to three lines. */
export function SummaryCard({
  icon,
  title,
  value,
  lines,
  tone,
  onPress,
  a11y,
}: {
  icon: IconName;
  title: string;
  value?: string | null;
  lines?: string[];
  tone?: 'recipes' | 'cooking' | 'money' | 'home' | 'world';
  onPress: () => void;
  a11y?: string;
}) {
  const fg = tone ? colors[tone] : colors.ink;
  const bg = tone ? colors[`${tone}-wash` as 'home-wash'] : colors.sunken;
  const shown = (lines ?? []).slice(0, 3);
  return (
    <Appear>
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={a11y ?? [title, value, ...shown].filter(Boolean).join(', ')}
      onPress={onPress}
      style={({ pressed }) => [styles.card, { padding: space.s4, gap: space.s2, transform: [{ scale: pressed ? 0.98 : 1 }], opacity: pressed ? 0.92 : 1 }]}
    >
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3 }}>
        <View style={{ width: 36, height: 36, borderRadius: 18, backgroundColor: bg, alignItems: 'center', justifyContent: 'center' }}>
          <Icon name={icon} size={20} color={fg} />
        </View>
        <Text style={[styles.label, { flex: 1 }]}>{title}</Text>
        <Icon name="chevron" size={18} color={colors['ink-soft']} />
      </View>
      {value ? <Text style={styles.subheading}>{value}</Text> : null}
      {shown.map((l, i) => (
        <Text key={i} style={styles.meta} numberOfLines={2}>
          {l}
        </Text>
      ))}
    </Pressable>
    </Appear>
  );
}
