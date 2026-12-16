// Savings goals: a target, deposits and withdrawals, and what to put aside each month.

import AsyncStorage from '@react-native-async-storage/async-storage';
import { randomUUID } from 'expo-crypto';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { useHub } from '../data/hub';
import { progress, type Refusal } from '../features/bills';
import { DEFAULT_CURRENCY, cachedCurrency, centsToInput, formatMoney } from '../features/money';
import { formatDay, today } from '../features/text';
import { rowId, sameSpace, type Space } from '../offline/collection';
import { Button, Field, Text, space as gap, styles } from '../ui/kit';
import { useDock } from '../ui/dock';
import { Confirm, Dialog, EmptyCard, RowsCard } from '../ui/parts';
import { SyncNotice } from '../ui/SyncNotice';

const refusalKeys: Record<Refusal, string> = {
  name: 'error-bill-name',
  amount: 'error-saving-amount',
  day: 'error-money-day',
  note: 'error-money-note',
  category: 'error-saving-goal',
  split: 'error-money-split',
  date: 'error-money-day',
};

export function SavingsView({ space }: { space: Space }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const { savingGoals: goals, savingEntries: entries } = hub;
  const [goal, setGoal] = useState<{ row: string | null; name: string; target: string; date: string } | null>(null);
  const [deposit, setDeposit] = useState<{ goal: string; sign: 1 | -1; amount: string; day: string; note: string } | null>(null);
  const [history, setHistory] = useState<string | null>(null);
  const [removing, setRemoving] = useState<{ row: string; name: string } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [currency, setCurrency] = useState(DEFAULT_CURRENCY);
  const spaceId = space.kind === 'household' ? space.id : null;
  useEffect(() => {
    void cachedCurrency(space, AsyncStorage).then(setCurrency);
  }, [spaceId]); // eslint-disable-line react-hooks/exhaustive-deps

  const money = (cents: number) => formatMoney(cents, currency, i18n.language);
  const list = goals
    .entries()
    .filter((e) => sameSpace(e.data.space, space))
    .map((e) => ({ id: rowId(e.target), name: e.data.name, target: e.data.target, date: e.data.date ?? null, waiting: hub.offline && e.waiting }))
    .sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()) || a.id.localeCompare(b.id));

  useDock({ onAdd: () => { setError(null); setGoal({ row: null, name: '', target: '', date: '' }); }, addLabel: t('savings-add') });

  const close = () => {
    setGoal(null);
    setDeposit(null);
    setError(null);
  };

  const saveGoal = () => {
    if (!goal) return;
    const input = { name: goal.name, target: goal.target, date: goal.date };
    let refusal: Refusal | null;
    if (goal.row === null) refusal = goals.add(space, input, randomUUID());
    else {
      const target = goals.target(goal.row);
      refusal = target ? goals.edit(target, input) : null;
    }
    if (refusal) return setError(t(refusalKeys[refusal]));
    close();
    hub.save();
  };

  const saveDeposit = () => {
    if (!deposit) return;
    const refusal = entries.add(space, deposit.goal, deposit.sign, deposit.amount, deposit.day, deposit.note, randomUUID());
    if (refusal) return setError(t(refusalKeys[refusal]));
    close();
    hub.save();
  };

  return (
    <View style={{ gap: gap.s4 }}>
      <SyncNotice />
      <Dialog visible={goal !== null} title={goal?.row === null ? t('savings-add') : t('money-change')} error={error} onClose={close}>
        {goal ? (
          <>
            <Field label={t('bills-field-name')} value={goal.name} onChangeText={(name) => setGoal({ ...goal, name })} />
            <Field label={t('savings-field-target', { currency })} value={goal.target} keyboardType="decimal-pad" onChangeText={(target) => setGoal({ ...goal, target })} />
            <Field label={t('savings-field-date')} value={goal.date} autoCapitalize="none" onChangeText={(date) => setGoal({ ...goal, date })} />
            <View style={styles.row}>
              <Button primary label={t('money-save')} onPress={saveGoal} />
              <Button outline label={t('money-cancel')} onPress={close} />
            </View>
          </>
        ) : null}
      </Dialog>
      <Dialog visible={deposit !== null} title={deposit?.sign === -1 ? t('savings-withdraw') : t('savings-deposit')} error={error} onClose={close}>
        {deposit ? (
          <>
            <Field label={t('money-field-amount', { currency })} value={deposit.amount} keyboardType="decimal-pad" onChangeText={(amount) => setDeposit({ ...deposit, amount })} />
            <Field label={t('money-field-day')} value={deposit.day} autoCapitalize="none" onChangeText={(day) => setDeposit({ ...deposit, day })} />
            <Field label={t('money-field-note')} value={deposit.note} onChangeText={(note) => setDeposit({ ...deposit, note })} />
            <View style={styles.row}>
              <Button primary label={t('money-save')} onPress={saveDeposit} />
              <Button outline label={t('money-cancel')} onPress={close} />
            </View>
          </>
        ) : null}
      </Dialog>
      <Confirm
        visible={removing !== null}
        title={t('savings-delete-title', { name: removing?.name ?? '' })}
        note={t('savings-delete-note')}
        confirm={t('savings-delete')}
        cancel={t('money-cancel')}
        onConfirm={() => {
          const target = removing ? goals.target(removing.row) : null;
          if (target) goals.remove(target);
          setRemoving(null);
          hub.save();
        }}
        onClose={() => setRemoving(null)}
      />

      {list.length === 0 ? (
        <EmptyCard icon="savings" title={t('savings-empty-title')} note={t('savings-empty-note')} />
      ) : (
        list.map((g) => {
          const saved = entries.saved(g.id);
          const p = progress(g.target, saved, g.date, today());
          const past = entries.rows(g.id, hub.offline);
          return (
            <RowsCard key={g.id}>
              <Text style={styles.name}>{g.name}</Text>
              <View accessibilityElementsHidden importantForAccessibility="no-hide-descendants" style={{ height: gap.s2, borderRadius: gap.s2, backgroundColor: '#8884', overflow: 'hidden' }}>
                <View style={{ height: gap.s2, width: `${p.percent}%`, backgroundColor: '#888' }} />
              </View>
              <Text accessibilityLiveRegion="polite" style={styles.meta}>{t('savings-progress', { saved: money(saved), target: money(g.target), percent: p.percent })}</Text>
              {p.reached ? <Text style={styles.meta}>{t('savings-reached')}</Text> : null}
              {p.monthly !== null && g.date ? <Text style={styles.meta}>{t('savings-monthly', { amount: money(p.monthly), date: formatDay(g.date, i18n.language) })}</Text> : null}
              {g.waiting ? <Text style={styles.meta}>{t('tasks-waiting')}</Text> : null}
              <View style={[styles.row, { flexWrap: 'wrap' }]}>
                <Button small primary label={t('savings-deposit')} a11y={t('savings-deposit-named', { name: g.name })} onPress={() => { setError(null); setDeposit({ goal: g.id, sign: 1, amount: '', day: today(), note: '' }); }} />
                <Button small label={t('savings-withdraw')} a11y={t('savings-withdraw-named', { name: g.name })} onPress={() => { setError(null); setDeposit({ goal: g.id, sign: -1, amount: '', day: today(), note: '' }); }} />
                <Button small label={t('savings-history')} a11y={t('savings-history-named', { name: g.name })} onPress={() => setHistory(history === g.id ? null : g.id)} />
                <Button small label={t('money-change')} a11y={t('bills-change-named', { name: g.name })} onPress={() => { setError(null); setGoal({ row: g.id, name: g.name, target: centsToInput(g.target), date: g.date ?? '' }); }} />
                <Button small label={t('savings-delete')} a11y={t('savings-delete-named', { name: g.name })} onPress={() => setRemoving({ row: g.id, name: g.name })} />
              </View>
              {history === g.id
                ? past.length === 0
                  ? <Text style={styles.note}>{t('savings-history-empty')}</Text>
                  : past.map((e) => (
                      <View key={e.id} style={{ gap: gap.s2 }}>
                        <Text style={styles.name}>{`${e.amount > 0 ? '+' : '−'}${money(Math.abs(e.amount))} · ${formatDay(e.day, i18n.language)}`}</Text>
                        {e.note ? <Text style={styles.meta}>{e.note}</Text> : null}
                        <Button small label={t('money-remove')} a11y={t('savings-entry-remove-named', { amount: money(Math.abs(e.amount)) })} onPress={() => { if (entries.remove(e.id)) hub.save(); else setError(t('error-saving-amount')); }} />
                      </View>
                    ))
                : null}
            </RowsCard>
          );
        })
      )}
      {error && !goal && !deposit ? <Text accessibilityRole="alert" style={styles.note}>{error}</Text> : null}
    </View>
  );
}
