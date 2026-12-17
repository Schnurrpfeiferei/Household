// Budgets: a limit for the month, in total or for a category, and how far along it is.
import { randomUUID } from 'expo-crypto';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { useHub } from '../../data/hub';
import { budgetLines, centsToInput, monthOf, summarize } from '../../features/money';
import { today } from '../../features/text';
import type { Space } from '../../offline/collection';
import { BottomSheet, ChipFilter } from '../../ui/design';
import { useDock } from '../../ui/dock';
import { Button, Field, Text, colors, space as gap, styles } from '../../ui/kit';
import { EmptyCard, RowsCard } from '../../ui/parts';
import { refusalKeys, useMoneyBasics } from './basics';

export function BudgetsScreen({ space }: { space: Space }) {
  const { t } = useTranslation();
  const hub = useHub();
  const { budgets, expenses } = hub;
  const { currency, options, money } = useMoneyBasics(space);
  const [budget, setBudget] = useState<{ category: string; amount: string } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const open = (b: { category: string; amount: string }) => {
    setError(null);
    setBudget(b);
  };
  useDock({ onAdd: () => open({ category: '', amount: '' }), addLabel: t('money-budget-set') });

  const lines = budgetLines(budgets.rows(space, hub.offline), summarize(expenses.rows(space, monthOf(today()), { category: null, search: '' }, false)));
  const saveBudget = () => {
    if (!budget) return;
    const refusal = budgets.set(space, budget.category || null, budget.amount, randomUUID());
    if (refusal) return setError(t(refusalKeys[refusal]));
    setBudget(null);
    hub.save();
  };

  return (
    <View style={{ gap: gap.s4 }}>
      {budget ? (
        <BottomSheet
          visible
          title={t('money-budget-set')}
          onClose={() => setBudget(null)}
          closeLabel={t('action-close')}
          error={error}
          footer={<Button primary label={t('money-save')} onPress={saveBudget} />}
        >
          <ChipFilter
            label={t('money-field-category')}
            value={budget.category}
            options={[{ value: '', label: t('money-budget-total') }, ...options.map((c) => ({ value: c.id, label: c.name }))]}
            onChange={(category) => setBudget({ ...budget, category })}
          />
          <Field label={t('money-budget-amount', { currency })} value={budget.amount} keyboardType="decimal-pad" onChangeText={(amount) => setBudget({ ...budget, amount })} />
          <Text style={styles.note}>{t('money-budget-note')}</Text>
        </BottomSheet>
      ) : null}
      {lines.length === 0 ? <EmptyCard icon="budget" title={t('money-budget-empty-title')} note={t('money-budget-empty-note')} /> : null}
      {lines.length ? (
        <RowsCard>
          {lines.map((l) => (
            <View key={l.id} style={{ gap: gap.s2 }}>
              <Text style={styles.name}>{`${l.name ?? t('money-budget-total')} · ${t(`money-budget-${l.state}`)}`}</Text>
              <View accessibilityElementsHidden importantForAccessibility="no-hide-descendants" style={{ height: gap.s2, borderRadius: gap.s2, backgroundColor: colors['ink-soft'], opacity: 0.25 }}>
                <View style={{ height: gap.s2, borderRadius: gap.s2, width: `${Math.min(l.percent, 100)}%`, backgroundColor: colors.ink }} />
              </View>
              <Text style={styles.meta}>
                {l.left >= 0
                  ? t('money-budget-left', { spent: money(l.spent), amount: money(l.amount), left: money(l.left), percent: l.percent })
                  : t('money-budget-over-line', { spent: money(l.spent), amount: money(l.amount), over: money(-l.left), percent: l.percent })}
              </Text>
              <View style={styles.row}>
                <Button small label={t('money-change')} a11y={t('money-budget-change-named', { name: l.name ?? t('money-budget-total') })} onPress={() => open({ category: l.category ?? '', amount: centsToInput(l.amount) })} />
                <Button
                  small
                  label={t('money-remove')}
                  a11y={t('money-budget-remove-named', { name: l.name ?? t('money-budget-total') })}
                  onPress={() => {
                    const target = budgets.target(l.id);
                    if (target) {
                      budgets.remove(target);
                      hub.save();
                    }
                  }}
                />
              </View>
            </View>
          ))}
        </RowsCard>
      ) : null}
    </View>
  );
}
