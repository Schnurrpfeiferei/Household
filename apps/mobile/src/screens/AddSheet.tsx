// The Add sheet (#153), opened by the centre button from every tab. One line
// of text (typed or spoken), then a tap on what it is: Task, Shopping,
// Expense, Recipe or Note saves it at once; the guessed kind is drawn solid and
// is also what the keyboard's return key and the footer button save. With an
// empty line a kind opens its full form. The space is the current one and can
// be changed here.

import { randomUUID } from 'expo-crypto';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, View } from 'react-native';

import { useHub } from '../data/hub';
import { SHEET_KINDS, TAB_KIND, expenseOf, guessKind, linkOf, shoppingOf, type SheetKind } from '../features/addGuess';
import { emptyFields, quickAdd, type Kind } from '../features/quickadd';
import { today } from '../features/text';
import { sameSpace, type Space } from '../offline/collection';
import { useListening } from '../platform/speech';
import type { SpaceOption } from '../shell/spaces';
import { BottomSheet, SpaceChip, useToast } from '../ui/design';
import { Icon, Text, TextInput, colors, focusBorder, radius, size, space, styles, useFocusRing } from '../ui/kit';

const ICONS: Record<SheetKind | 'scan', 'tasks' | 'cart' | 'coin' | 'recipes' | 'note' | 'scan'> = { task: 'tasks', shopping: 'cart', expense: 'coin', recipe: 'recipes', note: 'note', scan: 'scan' };
const LOCALES: Record<string, string> = { en: 'en-US', de: 'de-DE', es: 'es-ES', fr: 'fr-FR', it: 'it-IT' };

export function AddSheet({
  visible,
  onClose,
  tab,
  spaces,
  space: initialSpace,
  initialText,
  onRecipeLink,
  onScan,
  onMore,
}: {
  visible: boolean;
  onClose: () => void;
  /** The tab it was opened from; it suggests the kind. */
  tab: string;
  spaces: SpaceOption[];
  space: Space;
  /** Text to start with, such as a link shared from another app. */
  initialText?: string | null;
  onRecipeLink: (url: string, space: Space) => void;
  onScan: (space: Space) => void;
  /** Opens the full form of a kind (also the kinds not shown here). */
  onMore: (kind: Kind | null, text: string, space: Space) => void;
}) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const toast = useToast();
  const [text, setText] = useState('');
  const [target, setTarget] = useState<Space>(initialSpace);
  const [error, setError] = useState<string | null>(null);
  const [voice, setVoice] = useState(false);
  const [focused, ring] = useFocusRing();

  // Each time it opens: empty (or the shared link), in the current space.
  useEffect(() => {
    if (!visible) return;
    setText(initialText ?? '');
    setTarget(initialSpace);
    setError(null);
    setVoice(false);
  }, [visible]); // eslint-disable-line react-hooks/exhaustive-deps

  const listening = useListening(visible && voice, LOCALES[i18n.language] ?? 'en-US', (heard) => {
    setText((old) => (old ? `${old} ${heard}` : heard));
    setVoice(false);
  });
  useEffect(() => {
    if (listening === 'denied' || listening === 'unsupported' || listening === 'error') setVoice(false);
  }, [listening]);

  const guess = guessKind(text, TAB_KIND[tab] ?? 'task');
  const spaceLabel = spaces.find((s) => sameSpace(s.space, target))?.label ?? '';

  const done = (what: string, forToday = false) => {
    toast({ message: forToday ? t('add-done-today', { what }) : t('add-done', { what, space: spaceLabel }) });
    hub.save();
    onClose();
  };

  /** A shopping list to put an item on: the first of the space, or a new one. */
  const listFor = (s: Space): string | null => {
    const lists = hub.shoppingLists.inSpace(s);
    if (lists.length > 0) return lists[0].id;
    if (hub.shoppingLists.add(s, t('add-default-list'), randomUUID())) return null;
    return hub.shoppingLists.inSpace(s)[0]?.id ?? null;
  };

  const save = (kind: SheetKind) => {
    setError(null);
    const line = text.trim();
    if (!line) return onMore(kind, '', target);
    const fields = emptyFields(today());
    let refusal: string | null = null;
    switch (kind) {
      case 'task':
        // From Today a task is for today, so it shows up where it was added (#192).
        refusal = quickAdd(hub, target, 'task', { ...fields, text: line, due: tab === 'today' ? today() : '' }, randomUUID());
        break;
      case 'note':
        refusal = quickAdd(hub, target, 'note', { ...fields, text: line }, randomUUID());
        break;
      case 'shopping': {
        const item = shoppingOf(line);
        const list = listFor(target);
        if (!list) return setError(t('quick-no-lists'));
        refusal = quickAdd(hub, target, 'shopping', { ...fields, text: item.name, amount: item.amount, where: list }, randomUUID());
        break;
      }
      case 'expense': {
        const expense = expenseOf(line);
        if (!expense) return setError(t('add-expense-needs-amount'));
        refusal = quickAdd(hub, target, 'expense', { ...fields, text: expense.note, amount: expense.amount }, randomUUID());
        break;
      }
      case 'recipe': {
        const link = linkOf(line);
        if (link) {
          onClose();
          return onRecipeLink(link, target);
        }
        refusal = quickAdd(hub, target, 'recipe', { ...fields, text: line }, randomUUID());
        break;
      }
    }
    if (refusal) return setError(t(refusal));
    done(kind === 'shopping' ? shoppingOf(line).name : kind === 'expense' ? (expenseOf(line)?.note || line) : line, kind === 'task' && tab === 'today');
  };

  const kindButton = (kind: SheetKind | 'scan') => {
    const primary = kind === guess && text.trim() !== '';
    const label = t(`add-kind-${kind}`);
    return (
      <Pressable
        key={kind}
        accessibilityRole="button"
        accessibilityLabel={text.trim() && kind !== 'scan' ? t('add-as', { kind: label }) : label}
        onPress={() => (kind === 'scan' ? (onClose(), onScan(target)) : save(kind))}
        style={({ pressed }) => ({
          flexBasis: '31%',
          flexGrow: 1,
          minHeight: 72,
          borderRadius: radius.medium,
          alignItems: 'center',
          justifyContent: 'center',
          gap: space.s1,
          padding: space.s2,
          backgroundColor: primary ? colors.inverse : colors.sunken,
          transform: [{ scale: pressed ? 0.97 : 1 }],
        })}
      >
        <Icon name={ICONS[kind]} size={24} color={primary ? colors['on-inverse'] : colors.ink} />
        <Text style={{ fontWeight: '600', textAlign: 'center', color: primary ? colors['on-inverse'] : colors.ink }}>{label}</Text>
      </Pressable>
    );
  };

  return (
    <BottomSheet
      visible={visible}
      title={t('quick-title')}
      closeLabel={t('action-close')}
      onClose={onClose}
      error={error}
      footer={
        <Pressable
          accessibilityRole="button"
          onPress={() => save(guess)}
          disabled={!text.trim()}
          style={[styles.button, styles.primary, { minHeight: size.touch, opacity: text.trim() ? 1 : 0.5 }]}
        >
          <Text style={[styles.buttonText, styles.primaryText]}>{t('add-as', { kind: t(`add-kind-${guess}`) })}</Text>
        </Pressable>
      }
    >
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: space.s2 }} accessibilityLabel={t('add-space')}>
        <Text style={styles.meta}>{t('add-space')}</Text>
        {spaces.map((s) => {
          const selected = sameSpace(s.space, target);
          return (
            <Pressable
              key={s.space.kind === 'personal' ? 'p' : s.space.id}
              accessibilityRole="button"
              accessibilityState={{ selected }}
              accessibilityLabel={s.label}
              onPress={() => setTarget(s.space)}
              hitSlop={8}
              style={{ borderRadius: radius.pill, borderWidth: 2, borderColor: selected ? colors.ink : 'transparent' }}
            >
              <SpaceChip name={s.label} space={s.space} />
            </Pressable>
          );
        })}
      </View>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s2, minHeight: size.touch + space.s2, borderRadius: radius.medium, borderWidth: 1.5, borderColor: colors.control, backgroundColor: colors.surface, paddingLeft: space.s4, ...focusBorder(focused) }}>
        <TextInput
          {...ring}
          accessibilityLabel={t('add-field')}
          placeholder={t('add-placeholder')}
          value={text}
          onChangeText={(v) => {
            setText(v);
            setError(null);
          }}
          onSubmitEditing={() => text.trim() && save(guess)}
          returnKeyType="done"
          autoFocus
          style={{ flex: 1, minHeight: size.touch, fontSize: 17 }}
        />
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={t(voice ? 'add-voice-stop' : 'add-voice')}
          accessibilityState={{ selected: voice }}
          onPress={() => setVoice(!voice)}
          style={{ width: size.touch, height: size.touch, alignItems: 'center', justifyContent: 'center', borderRadius: radius.pill, backgroundColor: voice ? colors.inverse : 'transparent' }}
        >
          <Icon name="mic" color={voice ? colors['on-inverse'] : colors.ink} />
        </Pressable>
      </View>
      {listening === 'listening' ? <Text accessibilityLiveRegion="polite" style={styles.meta}>{t('add-listening')}</Text> : null}
      {listening === 'denied' || listening === 'unsupported' ? <Text style={styles.meta}>{t(`cooking-voice-${listening}`)}</Text> : null}
      <Text style={styles.note}>{t(text.trim() ? 'add-hint-typed' : 'add-hint-empty')}</Text>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: space.s2 }}>
        {SHEET_KINDS.map(kindButton)}
        {kindButton('scan')}
      </View>
      <Pressable accessibilityRole="button" onPress={() => onMore(null, text, target)} style={{ minHeight: size.touch, flexDirection: 'row', alignItems: 'center', gap: space.s2 }}>
        <Text style={[styles.label, { flex: 1 }]}>{t('add-more')}</Text>
        <Icon name="chevron" size={18} color={colors['ink-soft']} />
      </Pressable>
    </BottomSheet>
  );
}
