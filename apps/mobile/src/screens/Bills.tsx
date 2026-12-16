// Bills that come back: due soonest first, paid in one step.

import AsyncStorage from '@react-native-async-storage/async-storage';
import { randomUUID } from 'expo-crypto';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { useHub } from '../data/hub';
import { REPEATS, type Refusal } from '../features/bills';
import { cachedCurrency, centsToInput, formatMoney, DEFAULT_CURRENCY, type Split } from '../features/money';
import { formatDay, today } from '../features/text';
import type { Space } from '../offline/collection';
import { Button, Choice, Field, Text, space as gap, styles } from '../ui/kit';
import { useDock } from '../ui/dock';
import { Dialog, EmptyCard, RowsCard } from '../ui/parts';
import { SyncNotice } from '../ui/SyncNotice';

const refusalKeys: Record<Refusal, string> = {
  name: 'error-bill-name',
  amount: 'error-money-amount',
  day: 'error-money-day',
  note: 'error-bill-repeat',
  category: 'error-money-category',
  split: 'error-money-split',
  date: 'error-money-day',
};

interface Draft {
  row: string | null;
  name: string;
  amount: string;
  due: string;
  repeat: string;
  category: string;
}

interface Paying {
  row: string;
  day: string;
  payer: number;
  split: string;
}

export function BillsView({ space, start }: { space: Space; start?: string }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const { bills, expenses, expenseCategories: categories } = hub;
  const [draft, setDraft] = useState<Draft | null>(null);
  const [paying, setPaying] = useState<Paying | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [currency, setCurrency] = useState(DEFAULT_CURRENCY);
  const spaceId = space.kind === 'household' ? space.id : null;
  useEffect(() => {
    void cachedCurrency(space, AsyncStorage).then(setCurrency);
  }, [spaceId]); // eslint-disable-line react-hooks/exhaustive-deps

  const people = space.kind === 'household' ? (hub.households.find((h) => h.id === spaceId)?.members ?? []) : [];
  const nameOf = (id: number) => people.find((m) => m.id === id)?.name || t('money-someone');
  const rows = bills.rows(space, hub.offline);
  const options = categories.inSpace(space);
  const money = (cents: number) => formatMoney(cents, currency, i18n.language);

  const openNew = () => {
    setError(null);
    setDraft({ row: null, name: '', amount: '', due: today(), repeat: 'monthly', category: '' });
  };
  useDock({ onAdd: openNew, addLabel: t('bills-add') });
  // Opened from Money's "Add bill": the form opens at once.
  useEffect(() => {
    if (start === 'add') openNew();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const close = () => {
    setDraft(null);
    setPaying(null);
    setError(null);
  };

  const save = () => {
    if (!draft) return;
    const input = { name: draft.name, amount: draft.amount, due: draft.due, repeat: draft.repeat, categoryRow: draft.category || null };
    let refusal: Refusal | null;
    if (draft.row === null) refusal = bills.add(space, input, randomUUID());
    else {
      const target = bills.target(draft.row);
      refusal = target ? bills.edit(target, input) : null;
    }
    if (refusal) return setError(t(refusalKeys[refusal]));
    close();
    hub.save();
  };

  const openPay = (row: string) => {
    const bill = rows.find((r) => r.id === row);
    if (!bill) return;
    setError(null);
    // The payer and split start from the last payment, then the person.
    const kind = bill.lastSplit?.kind === 'percent' ? 'none' : (bill.lastSplit?.kind ?? 'none');
    setPaying({ row, day: today(), payer: bill.lastPayer ?? hub.user.id, split: kind === 'alone' ? 'none' : kind });
  };

  const confirmPay = () => {
    if (!paying) return;
    let split: Split | null = null;
    if (paying.split === 'equal' || paying.split === 'others') split = { kind: paying.split };
    const bill = rows.find((r) => r.id === paying.row);
    // A percentage split from the last time stays as it was when not changed.
    if (paying.split === 'none' && bill?.lastSplit?.kind === 'percent') split = bill.lastSplit;
    const refusal = bills.pay(paying.row, { key: randomUUID(), day: paying.day, payer: space.kind === 'household' ? paying.payer : null, split: space.kind === 'household' ? split : null }, expenses);
    if (refusal) return setError(t(refusalKeys[refusal]));
    close();
    hub.save();
  };

  return (
    <View style={{ gap: gap.s4 }}>
      <SyncNotice />
      <Dialog visible={draft !== null} title={draft?.row === null ? t('bills-add') : t('money-change')} error={error} onClose={close}>
        {draft ? (
          <>
            <Field label={t('bills-field-name')} value={draft.name} onChangeText={(name) => setDraft({ ...draft, name })} />
            <Field label={t('money-field-amount', { currency })} value={draft.amount} keyboardType="decimal-pad" onChangeText={(amount) => setDraft({ ...draft, amount })} />
            <Field label={t('bills-field-due')} value={draft.due} autoCapitalize="none" onChangeText={(due) => setDraft({ ...draft, due })} />
            <Choice label={t('bills-field-repeat')} value={draft.repeat} options={REPEATS.map((r) => ({ value: r as string, label: t(`bills-repeat-${r}`) }))} onChange={(repeat) => setDraft({ ...draft, repeat })} />
            <Choice label={t('money-field-category')} value={draft.category} options={[{ value: '', label: t('money-no-category') }, ...options.map((c) => ({ value: c.id, label: c.name }))]} onChange={(category) => setDraft({ ...draft, category })} />
            <View style={styles.row}>
              <Button primary label={t('money-save')} onPress={save} />
              <Button outline label={t('money-cancel')} onPress={close} />
            </View>
          </>
        ) : null}
      </Dialog>
      <Dialog visible={paying !== null} title={t('bills-pay')} error={error} onClose={close}>
        {paying ? (
          <>
            <Field label={t('bills-field-paid-day')} value={paying.day} autoCapitalize="none" onChangeText={(day) => setPaying({ ...paying, day })} />
            {people.length > 0 ? (
              <>
                <Choice label={t('money-field-payer')} value={paying.payer} options={people.map((m) => ({ value: m.id, label: nameOf(m.id) }))} onChange={(payer) => setPaying({ ...paying, payer })} />
                <Choice
                  label={t('money-field-split')}
                  value={paying.split}
                  options={[
                    { value: 'none', label: t('money-split-none') },
                    { value: 'equal', label: t('money-split-equal') },
                    { value: 'others', label: t('money-split-others') },
                  ]}
                  onChange={(split) => setPaying({ ...paying, split })}
                />
              </>
            ) : null}
            <View style={styles.row}>
              <Button primary label={t('bills-pay')} onPress={confirmPay} />
              <Button outline label={t('money-cancel')} onPress={close} />
            </View>
          </>
        ) : null}
      </Dialog>

      {rows.length === 0 ? (
        <EmptyCard icon="bill" title={t('bills-empty-title')} note={t('bills-empty-note')} />
      ) : (
        <RowsCard>
          {rows.map((r) => {
            const overdue = r.due < today();
            return (
              <View key={r.id} style={{ gap: gap.s2 }}>
                <Text style={styles.name}>{`${r.name} · ${money(r.amount)}`}</Text>
                <Text style={styles.meta}>{`${overdue ? t('bills-overdue') : t('bills-due')} ${formatDay(r.due, i18n.language)} · ${t(`bills-repeat-${r.repeat}`)}`}</Text>
                {r.waiting ? <Text style={styles.meta}>{t('tasks-waiting')}</Text> : null}
                <View style={[styles.row, { flexWrap: 'wrap' }]}>
                  <Button small primary label={t('bills-pay')} a11y={t('bills-pay-named', { name: r.name })} onPress={() => openPay(r.id)} />
                  <Button
                    small
                    label={t('money-change')}
                    a11y={t('bills-change-named', { name: r.name })}
                    onPress={() => {
                      setError(null);
                      setDraft({ row: r.id, name: r.name, amount: centsToInput(r.amount), due: r.due, repeat: r.repeat, category: r.category ?? '' });
                    }}
                  />
                  <Button
                    small
                    label={t('money-remove')}
                    a11y={t('bills-remove-named', { name: r.name })}
                    onPress={() => {
                      const target = bills.target(r.id);
                      if (target) {
                        bills.remove(target);
                        hub.save();
                      }
                    }}
                  />
                </View>
              </View>
            );
          })}
        </RowsCard>
      )}
    </View>
  );
}
