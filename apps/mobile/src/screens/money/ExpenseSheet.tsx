// Adding or changing an expense, in a sheet: the amount first, then the rest if wanted.
import { randomUUID } from 'expo-crypto';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { useHub } from '../../data/hub';
import { centsToInput, parsePercent, type ExpenseRow, type Refusal, type Split } from '../../features/money';
import { today } from '../../features/text';
import type { Space } from '../../offline/collection';
import { BottomSheet, ChipFilter } from '../../ui/design';
import { Button, Choice, Field } from '../../ui/kit';
import { DayField } from '../../ui/parts';
import { refusalKeys, useMoneyBasics } from './basics';

export interface ExpenseDraft {
  row: string | null;
  amount: string;
  day: string;
  note: string;
  category: string;
  payer: number;
  /** `none`, `equal`, `others` or `percent` */
  split: string;
  percents: Record<number, string>;
}

export const newExpense = (payer: number): ExpenseDraft => ({ row: null, amount: '', day: today(), note: '', category: '', payer, split: 'none', percents: {} });

export function expenseDraft(r: ExpenseRow, me: number): ExpenseDraft {
  const percents: Record<number, string> = {};
  if (r.split?.kind === 'percent') for (const s of r.split.shares) percents[s.user] = String(s.bp / 100).replace('.', ',');
  return {
    row: r.id,
    amount: centsToInput(r.amount),
    day: r.day,
    note: r.note,
    category: r.category ?? '',
    payer: r.payer ?? me,
    split: r.split?.kind === 'alone' || !r.split ? 'none' : r.split.kind,
    percents,
  };
}

export function ExpenseSheet({ space, initial, onClose, onSaved }: { space: Space; initial: ExpenseDraft; onClose: () => void; onSaved?: (day: string) => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const { currency, people, nameOf, options } = useMoneyBasics(space);
  const [draft, setDraft] = useState(initial);
  const [error, setError] = useState<string | null>(null);

  const save = () => {
    let split: Split | null = null;
    if (draft.split === 'equal' || draft.split === 'others') split = { kind: draft.split };
    else if (draft.split === 'percent') {
      const shares: { user: number; bp: number }[] = [];
      for (const m of people) {
        if (!(draft.percents[m.id] ?? '').trim()) continue;
        const bp = parsePercent(draft.percents[m.id]);
        if (bp === null) return setError(t('error-money-split'));
        shares.push({ user: m.id, bp });
      }
      split = { kind: 'percent', shares };
    }
    const input = { amount: draft.amount, day: draft.day, note: draft.note, categoryRow: draft.category || null, payer: space.kind === 'household' ? draft.payer : null, split };
    let refusal: Refusal | null;
    if (draft.row === null) refusal = hub.expenses.add(space, input, randomUUID());
    else {
      const target = hub.expenses.target(draft.row);
      refusal = target ? hub.expenses.edit(target, input) : null;
    }
    if (refusal) return setError(t(refusalKeys[refusal]));
    hub.save();
    onSaved?.(draft.day);
    onClose();
  };

  return (
    <BottomSheet
      visible
      title={draft.row === null ? t('money-add') : t('money-change')}
      onClose={onClose}
      closeLabel={t('action-close')}
      error={error}
      footer={<Button primary label={draft.row === null ? t('money-save-new') : t('money-save')} onPress={save} />}
    >
      <Field
        label={t('money-field-amount', { currency })}
        value={draft.amount}
        autoFocus={draft.row === null}
        keyboardType="decimal-pad"
        onChangeText={(amount) => setDraft({ ...draft, amount })}
        onSubmitEditing={save}
      />
      <ChipFilter
        label={t('money-field-category')}
        value={draft.category}
        options={[{ value: '', label: t('money-no-category') }, ...options.map((c) => ({ value: c.id, label: c.name }))]}
        onChange={(category) => setDraft({ ...draft, category })}
      />
      <Field label={t('money-field-note')} value={draft.note} onChangeText={(note) => setDraft({ ...draft, note })} />
      <DayField label={t('money-field-day')} value={draft.day} onChange={(day) => setDraft({ ...draft, day })} />
      {people.length > 0 ? (
        <>
          <Choice label={t('money-field-payer')} value={draft.payer} options={people.map((m) => ({ value: m.id, label: nameOf(m.id) }))} onChange={(payer) => setDraft({ ...draft, payer })} />
          <Choice
            label={t('money-field-split')}
            value={draft.split}
            options={[
              { value: 'none', label: t('money-split-none') },
              { value: 'equal', label: t('money-split-equal') },
              { value: 'others', label: t('money-split-others') },
              { value: 'percent', label: t('money-split-percent') },
            ]}
            onChange={(split) => setDraft({ ...draft, split })}
          />
          {draft.split === 'percent'
            ? people.map((m) => (
                <Field
                  key={m.id}
                  label={t('money-percent-of', { name: nameOf(m.id) })}
                  value={draft.percents[m.id] ?? ''}
                  keyboardType="decimal-pad"
                  onChangeText={(text) => setDraft({ ...draft, percents: { ...draft.percents, [m.id]: text } })}
                />
              ))
            : null}
        </>
      ) : null}
    </BottomSheet>
  );
}
