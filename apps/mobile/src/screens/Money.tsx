// Money: expenses by month and category.

import AsyncStorage from '@react-native-async-storage/async-storage';
import { randomUUID } from 'expo-crypto';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { request, type Member } from '../api/client';
import { useHub } from '../data/hub';
import {
  CURRENCIES,
  balances,
  budgetLines,
  parsePercent,
  settle,
  type Split,
  DEFAULT_CURRENCY,
  cachedCurrency,
  centsToInput,
  formatMoney,
  loadSeeded,
  monthOf,
  rememberCurrency,
  saveSeeded,
  shiftMonth,
  summarize,
  type Filter,
  type Refusal,
} from '../features/money';
import { formatDay, today } from '../features/text';
import type { Space } from '../offline/collection';
import { Button, Choice, Field, Text, colors, space as gap, styles } from '../ui/kit';
import { useDock } from '../ui/dock';
import { Confirm, Dialog, EmptyCard, RowsCard } from '../ui/parts';
import { SyncNotice } from '../ui/SyncNotice';
import { BillsView } from './Bills';
import { ReceiptsView } from './Receipts';
import { SavingsView } from './Savings';

const refusalKeys: Record<Refusal, string> = {
  name: 'error-money-name',
  amount: 'error-money-amount',
  day: 'error-money-day',
  note: 'error-money-note',
  category: 'error-money-category',
  split: 'error-money-split',
};

interface Draft {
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

function ExpensesView({ space }: { space: Space }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const { expenses, expenseCategories: categories, budgets } = hub;
  const [month, setMonth] = useState(monthOf(today()));
  const [filter, setFilter] = useState<Filter>({ category: null, search: '' });
  const [draft, setDraft] = useState<Draft | null>(null);
  const [manage, setManage] = useState<{ row: string | null; name: string } | null>(null);
  const [removing, setRemoving] = useState<{ row: string; name: string } | null>(null);
  const [picking, setPicking] = useState(false);
  const [budget, setBudget] = useState<{ category: string; amount: string } | null>(null);
  const [currency, setCurrency] = useState(DEFAULT_CURRENCY);
  const [error, setError] = useState<string | null>(null);
  const [report, setReport] = useState<string | null>(null);

  const people: Member[] = space.kind === 'household' ? (hub.households.find((h) => h.id === space.id)?.members ?? []) : [];
  const nameOf = (id: number) => people.find((m) => m.id === id)?.name || t('money-someone');
  const spaceId = space.kind === 'household' ? space.id : null;
  useEffect(() => {
    let live = true;
    void cachedCurrency(space, AsyncStorage).then((c) => live && setCurrency(c));
    const query = spaceId === null ? '' : `?household=${spaceId}`;
    request<{ currency: string }>('GET', `/api/money/currency${query}`)
      .then(async (r) => {
        await rememberCurrency(space, r.currency, AsyncStorage);
        if (live) setCurrency(r.currency);
      })
      .catch(() => undefined);
    return () => {
      live = false;
    };
    // The space is its id or personal; a new object each render must not refetch.
  }, [spaceId]); // eslint-disable-line react-hooks/exhaustive-deps

  // A new space starts with the built-in categories in the language of the app.
  useEffect(() => {
    let live = true;
    void loadSeeded(AsyncStorage).then((seeded) => {
      if (!live) return;
      if (categories.seed(space, (key) => t(`money-cat-${key}`), seeded)) {
        void saveSeeded(seeded, AsyncStorage);
        hub.save();
      }
    });
    return () => {
      live = false;
    };
  }, [spaceId]); // eslint-disable-line react-hooks/exhaustive-deps

  const options = categories.inSpace(space);
  const rows = expenses.rows(space, month, filter, hub.offline);
  const { total, byCategory } = summarize(rows);
  const lines = budgetLines(budgets.rows(space, hub.offline), { total, byCategory });
  const payments = people.length > 1 ? settle(balances(expenses.all(space), people.map((m) => m.id))) : [];
  const money = (cents: number) => formatMoney(cents, currency, i18n.language);
  const monthLabel = new Intl.DateTimeFormat(i18n.language, { month: 'long', year: 'numeric' }).format(new Date(`${month}-01T12:00:00`));

  useDock({ onAdd: () => openDraft(null), addLabel: t('money-add') });

  function openDraft(row: string | null) {
    setError(null);
    setReport(null);
    if (row === null) return setDraft({ row: null, amount: '', day: today(), note: '', category: '', payer: hub.user.id, split: 'none', percents: {} });
    const found = expenses.rows(space, month, { category: null, search: '' }, false).find((r) => r.id === row);
    if (!found) return;
    const percents: Record<number, string> = {};
    if (found.split?.kind === 'percent') for (const s of found.split.shares) percents[s.user] = String(s.bp / 100).replace('.', ',');
    setDraft({ row, amount: centsToInput(found.amount), day: found.day, note: found.note, category: found.category ?? '', payer: found.payer ?? hub.user.id, split: found.split?.kind === 'alone' || !found.split ? 'none' : found.split.kind, percents });
  }

  const close = () => {
    setDraft(null);
    setManage(null);
    setError(null);
  };

  const save = () => {
    if (!draft) return;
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
    if (draft.row === null) refusal = expenses.add(space, input, randomUUID());
    else {
      const target = expenses.target(draft.row);
      refusal = target ? expenses.edit(target, input) : null;
    }
    if (refusal) return setError(t(refusalKeys[refusal]));
    // Show the month of what was just saved.
    setMonth(monthOf(draft.day));
    close();
    hub.save();
  };

  const saveCategory = () => {
    if (!manage) return;
    let refusal: Refusal | null;
    if (manage.row === null) refusal = categories.add(space, manage.name, randomUUID());
    else {
      const target = categories.target(manage.row);
      refusal = target ? categories.rename(target, manage.name) : null;
    }
    if (refusal) return setError(t(refusalKeys[refusal]));
    setManage(null);
    setError(null);
    hub.save();
  };

  const saveBudget = () => {
    if (!budget) return;
    const refusal = budgets.set(space, budget.category || null, budget.amount, randomUUID());
    if (refusal) return setError(t(refusalKeys[refusal]));
    setBudget(null);
    setError(null);
    hub.save();
  };

  const chooseCurrency = async (next: string) => {
    setPicking(false);
    setReport(null);
    try {
      const done = await request<{ currency: string }>('PUT', '/api/money/currency', { space, currency: next });
      await rememberCurrency(space, done.currency, AsyncStorage);
      setCurrency(done.currency);
    } catch {
      setReport(t('money-currency-offline'));
    }
  };

  return (
    <View style={{ gap: gap.s4 }}>
      <SyncNotice />
      <Dialog visible={draft !== null} title={draft?.row === null ? t('money-add') : t('money-change')} error={error} onClose={close}>
        {draft ? (
          <>
            <Field label={t('money-field-amount', { currency })} value={draft.amount} keyboardType="decimal-pad" onChangeText={(amount) => setDraft({ ...draft, amount })} />
            <Field label={t('money-field-day')} value={draft.day} autoCapitalize="none" onChangeText={(day) => setDraft({ ...draft, day })} />
            <Choice label={t('money-field-category')} value={draft.category} options={[{ value: '', label: t('money-no-category') }, ...options.map((c) => ({ value: c.id, label: c.name }))]} onChange={(category) => setDraft({ ...draft, category })} />
            <Field label={t('money-field-note')} value={draft.note} onChangeText={(note) => setDraft({ ...draft, note })} />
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
                      <Field key={m.id} label={t('money-percent-of', { name: nameOf(m.id) })} value={draft.percents[m.id] ?? ''} keyboardType="decimal-pad" onChangeText={(text) => setDraft({ ...draft, percents: { ...draft.percents, [m.id]: text } })} />
                    ))
                  : null}
              </>
            ) : null}
            <View style={styles.row}>
              <Button primary label={draft.row === null ? t('money-save-new') : t('money-save')} onPress={save} />
              <Button outline label={t('money-cancel')} onPress={close} />
            </View>
          </>
        ) : null}
      </Dialog>
      <Dialog visible={manage !== null} title={manage?.row === null ? t('money-category-add') : t('money-category-rename')} error={error} onClose={close}>
        {manage ? (
          <>
            <Field label={t('money-category-name')} value={manage.name} onChangeText={(name) => setManage({ ...manage, name })} />
            <View style={styles.row}>
              <Button primary label={t('money-save')} onPress={saveCategory} />
              <Button outline label={t('money-cancel')} onPress={close} />
            </View>
          </>
        ) : null}
      </Dialog>
      <Dialog visible={budget !== null} title={t('money-budget-set')} error={error} onClose={() => { setBudget(null); setError(null); }}>
        {budget ? (
          <>
            <Choice label={t('money-field-category')} value={budget.category} options={[{ value: '', label: t('money-budget-total') }, ...options.map((c) => ({ value: c.id, label: c.name }))]} onChange={(category) => setBudget({ ...budget, category })} />
            <Field label={t('money-budget-amount', { currency })} value={budget.amount} keyboardType="decimal-pad" onChangeText={(amount) => setBudget({ ...budget, amount })} />
            <Text style={styles.note}>{t('money-budget-note')}</Text>
            <View style={styles.row}>
              <Button primary label={t('money-save')} onPress={saveBudget} />
              <Button outline label={t('money-cancel')} onPress={() => { setBudget(null); setError(null); }} />
            </View>
          </>
        ) : null}
      </Dialog>
      <Dialog visible={picking} title={t('money-currency')} onClose={() => setPicking(false)}>
        <Text style={styles.note}>{t('money-currency-note')}</Text>
        <View style={[styles.row, { flexWrap: 'wrap' }]}>
          {CURRENCIES.map((c) => (
            <Button key={c} small outline={c !== currency} label={c} onPress={() => void chooseCurrency(c)} />
          ))}
        </View>
      </Dialog>
      <Confirm
        visible={removing !== null}
        title={t('money-category-delete-title', { name: removing?.name ?? '' })}
        note={t('money-category-delete-note')}
        confirm={t('money-category-delete')}
        cancel={t('money-cancel')}
        onConfirm={() => {
          const target = removing ? categories.target(removing.row) : null;
          if (target) categories.remove(target);
          if (filter.category === removing?.row) setFilter({ ...filter, category: null });
          setRemoving(null);
          hub.save();
        }}
        onClose={() => setRemoving(null)}
      />

      <View style={[styles.row, { flexWrap: 'wrap' }]}>
        <Button small outline label={t('money-month-previous')} onPress={() => setMonth(shiftMonth(month, -1))} />
        <Button small outline label={t('money-month-this')} onPress={() => setMonth(monthOf(today()))} />
        <Button small outline label={t('money-month-next')} onPress={() => setMonth(shiftMonth(month, 1))} />
      </View>
      <Text accessibilityRole="header" style={styles.subheading}>{monthLabel}</Text>
      {report ? <Text accessibilityRole="alert" style={styles.note}>{report}</Text> : null}

      <RowsCard>
        <Text style={styles.label}>{t('money-total')}</Text>
        <Text accessibilityLiveRegion="polite" style={styles.display}>{money(total)}</Text>
        {byCategory.map((c) => (
          <View key={c.category ?? 'none'} style={styles.row}>
            <Text style={styles.name}>{c.name ?? t('money-no-category')}</Text>
            <Text style={styles.meta}>{money(c.cents)}</Text>
          </View>
        ))}
      </RowsCard>

      <Text accessibilityRole="header" style={styles.subheading}>{t('money-budgets')}</Text>
      <RowsCard>
        {lines.length === 0 ? <Text style={styles.note}>{t('money-budget-none')}</Text> : null}
        {lines.map((l) => (
          <View key={l.id} style={{ gap: gap.s2 }}>
            <Text style={styles.name}>{`${l.name ?? t('money-budget-total')} · ${t(`money-budget-${l.state}`)}`}</Text>
            <View accessibilityElementsHidden importantForAccessibility="no-hide-descendants" style={{ height: gap.s2, borderRadius: gap.s2, backgroundColor: colors['ink-soft'], opacity: 0.25 }}>
              <View style={{ height: gap.s2, borderRadius: gap.s2, width: `${Math.min(l.percent, 100)}%`, backgroundColor: colors.ink }} />
            </View>
            <Text style={styles.meta}>
              {l.left >= 0 ? t('money-budget-left', { spent: money(l.spent), amount: money(l.amount), left: money(l.left), percent: l.percent }) : t('money-budget-over-line', { spent: money(l.spent), amount: money(l.amount), over: money(-l.left), percent: l.percent })}
            </Text>
            <View style={styles.row}>
              <Button small label={t('money-change')} a11y={t('money-budget-change-named', { name: l.name ?? t('money-budget-total') })} onPress={() => { setError(null); setBudget({ category: l.category ?? '', amount: centsToInput(l.amount) }); }} />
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
      <Button outline label={t('money-budget-set')} onPress={() => { setError(null); setBudget({ category: '', amount: '' }); }} />

      {people.length > 1 ? (
        <>
          <Text accessibilityRole="header" style={styles.subheading}>{t('money-owes')}</Text>
          <RowsCard>
            {payments.length === 0 ? <Text style={styles.note}>{t('money-settled')}</Text> : null}
            {payments.map((p) => (
              <Text key={`${p.from}-${p.to}`} style={styles.name}>
                {t('money-pays', { from: nameOf(p.from), to: nameOf(p.to), amount: money(p.cents) })}
              </Text>
            ))}
          </RowsCard>
        </>
      ) : null}

      <Field label={t('money-search')} value={filter.search} autoCapitalize="none" onChangeText={(search) => setFilter({ ...filter, search })} />
      <Choice
        label={t('money-filter-category')}
        value={filter.category ?? ''}
        options={[{ value: '', label: t('money-all') }, { value: 'none', label: t('money-no-category') }, ...options.map((c) => ({ value: c.id, label: c.name }))]}
        onChange={(v) => setFilter({ ...filter, category: v === '' ? null : v })}
      />

      {rows.length === 0 ? (
        <EmptyCard title={t('money-empty-month-title')} note={t('money-empty-month-note')} />
      ) : (
        <RowsCard>
          {rows.map((r) => (
            <View key={r.id} style={{ gap: gap.s2 }}>
              <Text style={styles.name}>{`${money(r.amount)} · ${r.categoryName ?? t('money-no-category')}${r.payer !== null && people.length > 0 ? ` · ${t('money-paid-by', { name: nameOf(r.payer) })}` : ''}`}</Text>
              <Text style={styles.meta}>{r.note ? `${formatDay(r.day, i18n.language)} · ${r.note}` : formatDay(r.day, i18n.language)}</Text>
              {r.waiting ? <Text style={styles.meta}>{t('tasks-waiting')}</Text> : null}
              <View style={styles.row}>
                <Button small label={t('money-change')} a11y={t('money-change-named', { amount: money(r.amount) })} onPress={() => openDraft(r.id)} />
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

      <Text accessibilityRole="header" style={styles.subheading}>{t('money-categories')}</Text>
      <RowsCard>
        {options.map((c) => (
          <View key={c.id} style={{ gap: gap.s2 }}>
            <Text style={styles.name}>{c.name}</Text>
            <View style={styles.row}>
              <Button small label={t('money-category-rename')} a11y={t('money-category-rename-named', { name: c.name })} onPress={() => { setError(null); setManage({ row: c.id, name: c.name }); }} />
              <Button small label={t('money-category-delete')} a11y={t('money-category-delete-named', { name: c.name })} onPress={() => setRemoving({ row: c.id, name: c.name })} />
            </View>
          </View>
        ))}
      </RowsCard>
      <View style={[styles.row, { flexWrap: 'wrap' }]}>
        <Button outline label={t('money-category-add')} onPress={() => { setError(null); setManage({ row: null, name: '' }); }} />
        <Button outline label={t('money-currency-open', { currency })} onPress={() => setPicking(true)} />
      </View>
    </View>
  );
}

/** The money area: expenses, bills and savings goals. */
export function MoneyScreen({ space }: { space: Space }) {
  const { t } = useTranslation();
  const [view, setView] = useState<'expenses' | 'bills' | 'receipts' | 'savings'>('expenses');
  return (
    <View style={{ gap: gap.s4 }}>
      <Choice
        label={t('money-view')}
        value={view}
        options={[
          { value: 'expenses' as const, label: t('money-view-expenses') },
          { value: 'bills' as const, label: t('money-view-bills') },
          { value: 'receipts' as const, label: t('money-view-receipts') },
          { value: 'savings' as const, label: t('money-view-savings') },
        ]}
        onChange={setView}
      />
      {view === 'expenses' ? <ExpensesView space={space} /> : view === 'bills' ? <BillsView space={space} /> : view === 'receipts' ? <ReceiptsView space={space} /> : <SavingsView space={space} />}
    </View>
  );
}
