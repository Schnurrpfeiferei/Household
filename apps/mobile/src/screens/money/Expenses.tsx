// The expenses of a month: the total by category, a search, and the list.
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, View } from 'react-native';

import { useHub } from '../../data/hub';
import { monthOf, shiftMonth, summarize, type Filter } from '../../features/money';
import { formatDay, today } from '../../features/text';
import type { Space } from '../../offline/collection';
import { ChipFilter } from '../../ui/design';
import { useDock } from '../../ui/dock';
import { Icon, Text, colors, radius, size, space as gap, styles } from '../../ui/kit';
import { EmptyCard, RowsCard } from '../../ui/parts';
import { SyncNotice } from '../../ui/SyncNotice';
import { useMoneyBasics } from './basics';
import { ExpenseSheet, expenseDraft, newExpense, type ExpenseDraft } from './ExpenseSheet';

export function ExpensesScreen({ space }: { space: Space }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const { expenses } = hub;
  const { people, nameOf, options, money } = useMoneyBasics(space);
  const [month, setMonth] = useState(monthOf(today()));
  const [category, setCategory] = useState<string>('');
  const [editing, setEditing] = useState<ExpenseDraft | null>(null);

  const { search } = useDock({ onAdd: () => setEditing(newExpense(hub.user.id)), addLabel: t('money-add'), searchLabel: t('money-search') });
  const filter: Filter = { category: category === '' ? null : category, search };
  const rows = expenses.rows(space, month, filter, hub.offline);
  const { total, byCategory } = summarize(rows);
  const monthLabel = new Intl.DateTimeFormat(i18n.language, { month: 'long', year: 'numeric' }).format(new Date(`${month}-01T12:00:00`));

  return (
    <View style={{ gap: gap.s4 }}>
      <SyncNotice />
      {editing ? <ExpenseSheet space={space} initial={editing} onClose={() => setEditing(null)} onSaved={(day) => setMonth(monthOf(day))} /> : null}
      {/* One card: the month between its arrows, its total and the split by category (#220). */}
      <View style={[styles.sheet, { padding: gap.s4, gap: gap.s3 }]}>
        <View style={{ flexDirection: 'row', alignItems: 'center' }}>
          <Arrow icon="back" label={t('money-month-previous')} onPress={() => setMonth(shiftMonth(month, -1))} />
          <View style={{ flex: 1, alignItems: 'center', gap: 2 }}>
            <Text accessibilityRole="header" numberOfLines={1} style={styles.subheading}>
              {monthLabel}
            </Text>
            {month !== monthOf(today()) ? (
              <Pressable accessibilityRole="button" hitSlop={10} onPress={() => setMonth(monthOf(today()))}>
                <Text style={[styles.meta, { color: colors.ink, textDecorationLine: 'underline' }]}>{t('money-month-this')}</Text>
              </Pressable>
            ) : null}
          </View>
          <Arrow icon="chevron" label={t('money-month-next')} onPress={() => setMonth(shiftMonth(month, 1))} />
        </View>
        <View style={{ alignItems: 'center' }}>
          <Text accessibilityLabel={`${t('money-total')}: ${money(total)}`} accessibilityLiveRegion="polite" style={styles.display}>
            {money(total)}
          </Text>
        </View>
        {byCategory.length > 0 ? (
          <View style={{ gap: gap.s1, paddingTop: gap.s2, borderTopWidth: 1, borderTopColor: colors.line }}>
            {byCategory.map((c) => (
              <View key={c.category ?? 'none'} style={{ flexDirection: 'row', justifyContent: 'space-between' }}>
                <Text style={styles.meta}>{c.name ?? t('money-no-category')}</Text>
                <Text style={[styles.meta, { color: colors.ink }]}>{money(c.cents)}</Text>
              </View>
            ))}
          </View>
        ) : null}
      </View>
      <ChipFilter
        label={t('money-filter-category')}
        value={category}
        options={[{ value: '', label: t('money-all') }, { value: 'none', label: t('money-no-category') }, ...options.map((c) => ({ value: c.id, label: c.name }))]}
        onChange={setCategory}
      />
      {rows.length === 0 ? (
        <EmptyCard icon="coin" title={t('money-empty-month-title')} note={t('money-empty-month-note')} />
      ) : (
        <RowsCard>
          {rows.map((r) => (
            <View key={r.id} style={{ flexDirection: 'row', alignItems: 'center', gap: gap.s2 }}>
              <Pressable
                accessibilityRole="button"
                accessibilityLabel={t('money-change-named', { amount: money(r.amount) })}
                onPress={() => setEditing(expenseDraft(r, hub.user.id))}
                style={({ pressed }) => ({ flex: 1, gap: 2, minHeight: size.touch, justifyContent: 'center', opacity: pressed ? 0.7 : 1 })}
              >
                <Text style={styles.name}>{`${money(r.amount)} · ${r.categoryName ?? t('money-no-category')}${r.payer !== null && people.length > 0 ? ` · ${t('money-paid-by', { name: nameOf(r.payer) })}` : ''}`}</Text>
                <Text style={styles.meta}>{r.note ? `${formatDay(r.day, i18n.language)} · ${r.note}` : formatDay(r.day, i18n.language)}</Text>
                {r.waiting ? <Text style={styles.meta}>{t('tasks-waiting')}</Text> : null}
              </Pressable>
              <Pressable
                accessibilityRole="button"
                accessibilityLabel={t('money-remove-named', { amount: money(r.amount) })}
                onPress={() => {
                  const target = expenses.target(r.id);
                  if (target) {
                    expenses.remove(target);
                    hub.save();
                  }
                }}
                style={({ pressed }) => ({ width: size.touch, height: size.touch, alignItems: 'center', justifyContent: 'center', borderRadius: radius.pill, backgroundColor: pressed ? colors.sunken : 'transparent' })}
              >
                <Icon name="trash" size={18} color={colors['ink-soft']} />
              </Pressable>
            </View>
          ))}
        </RowsCard>
      )}
    </View>
  );
}

/** A round arrow button without a frame. */
function Arrow({ icon, label, onPress }: { icon: 'back' | 'chevron'; label: string; onPress: () => void }) {
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={label}
      onPress={onPress}
      style={({ pressed }) => ({ width: size.touch, height: size.touch, borderRadius: radius.pill, alignItems: 'center', justifyContent: 'center', backgroundColor: pressed ? colors.sunken : 'transparent' })}
    >
      <Icon name={icon} size={22} />
    </Pressable>
  );
}
