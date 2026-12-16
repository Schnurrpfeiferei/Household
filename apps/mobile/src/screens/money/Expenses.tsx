// The expenses of a month: the total by category, a search, and the list.
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { useHub } from '../../data/hub';
import { monthOf, shiftMonth, summarize, type Filter } from '../../features/money';
import { formatDay, today } from '../../features/text';
import type { Space } from '../../offline/collection';
import { ChipFilter } from '../../ui/design';
import { useDock } from '../../ui/dock';
import { Button, Text, space as gap, styles } from '../../ui/kit';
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
      <View style={[styles.row, { flexWrap: 'wrap' }]}>
        <Button small outline label={t('money-month-previous')} onPress={() => setMonth(shiftMonth(month, -1))} />
        <Button small outline label={t('money-month-this')} onPress={() => setMonth(monthOf(today()))} />
        <Button small outline label={t('money-month-next')} onPress={() => setMonth(shiftMonth(month, 1))} />
      </View>
      <Text accessibilityRole="header" style={styles.subheading}>
        {monthLabel}
      </Text>
      <RowsCard>
        <Text style={styles.label}>{t('money-total')}</Text>
        <Text accessibilityLiveRegion="polite" style={styles.display}>
          {money(total)}
        </Text>
        {byCategory.map((c) => (
          <View key={c.category ?? 'none'} style={styles.row}>
            <Text style={styles.name}>{c.name ?? t('money-no-category')}</Text>
            <Text style={styles.meta}>{money(c.cents)}</Text>
          </View>
        ))}
      </RowsCard>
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
            <View key={r.id} style={{ gap: gap.s2 }}>
              <Text style={styles.name}>{`${money(r.amount)} · ${r.categoryName ?? t('money-no-category')}${r.payer !== null && people.length > 0 ? ` · ${t('money-paid-by', { name: nameOf(r.payer) })}` : ''}`}</Text>
              <Text style={styles.meta}>{r.note ? `${formatDay(r.day, i18n.language)} · ${r.note}` : formatDay(r.day, i18n.language)}</Text>
              {r.waiting ? <Text style={styles.meta}>{t('tasks-waiting')}</Text> : null}
              <View style={styles.row}>
                <Button small label={t('money-change')} a11y={t('money-change-named', { amount: money(r.amount) })} onPress={() => setEditing(expenseDraft(r, hub.user.id))} />
                <Button
                  small
                  label={t('money-remove')}
                  a11y={t('money-remove-named', { amount: money(r.amount) })}
                  onPress={() => {
                    const target = expenses.target(r.id);
                    if (target) {
                      expenses.remove(target);
                      hub.save();
                    }
                  }}
                />
              </View>
            </View>
          ))}
        </RowsCard>
      )}
    </View>
  );
}
