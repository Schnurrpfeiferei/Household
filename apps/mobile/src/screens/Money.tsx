// The Money tab (#156): three cards (this month, bills due, savings), a card for who owes whom in a household,
// links to the other money screens, and the add actions at the bottom. Every list and form is on its own screen
// (screens/money/, Bills, Receipts, Savings).
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { useHub } from '../data/hub';
import { progress } from '../features/bills';
import { balances, budgetLines, monthOf, settle, summarize } from '../features/money';
import { formatDay, plusDays, today } from '../features/text';
import type { RouteName } from '../nav';
import { rowId, sameSpace, type Space } from '../offline/collection';
import { ListRow, SummaryCard } from '../ui/design';
import { useDock } from '../ui/dock';
import { RowsCard } from '../ui/parts';
import { SyncNotice } from '../ui/SyncNotice';
import { useMoneyBasics } from './money/basics';
import { ExpenseSheet, newExpense } from './money/ExpenseSheet';
import { space as gap } from '../ui/kit';

export function MoneyScreen({ space, onOpen }: { space: Space; onOpen: (name: RouteName, params?: Record<string, string>) => void }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const { people, nameOf, money } = useMoneyBasics(space);
  const [adding, setAdding] = useState(false);

  useDock({
    actions: [
      { key: 'scan', label: t('money-action-scan'), icon: 'scan', onPress: () => onOpen('receipts', { start: 'scan' }) },
      { key: 'bill', label: t('money-action-bill'), icon: 'bill', onPress: () => onOpen('bills', { start: 'add' }) },
      { key: 'add', label: t('money-action-expense'), icon: 'plus', primary: true, onPress: () => setAdding(true) },
    ],
  });

  const day = today();
  const month = hub.expenses.rows(space, monthOf(day), { category: null, search: '' }, false);
  const summary = summarize(month);
  const total = budgetLines(hub.budgets.rows(space, false), summary).find((l) => l.category === null) ?? null;
  const top = summary.byCategory[0];
  const monthLines = [
    total ? (total.left >= 0 ? t('money-card-left', { left: money(total.left) }) : t('money-card-over', { over: money(-total.left) })) : null,
    top ? `${top.name ?? t('money-no-category')} · ${money(top.cents)}` : null,
  ].filter((x): x is string => x !== null);

  const soon = plusDays(day, 7);
  const due = hub.bills.rows(space, false).filter((b) => b.due <= soon);
  const goals = hub.savingGoals
    .entries()
    .filter((e) => sameSpace(e.data.space, space))
    .map((e) => {
      const id = rowId(e.target);
      return { name: e.data.name, ...progress(e.data.target, hub.savingEntries.saved(id), e.data.date ?? null, day) };
    });

  const ids = people.map((m) => m.id);
  const payments = people.length > 1 ? settle(balances(hub.expenses.all(space), ids)) : [];

  return (
    <View style={{ gap: gap.s4 }}>
      <SyncNotice />
      {adding ? <ExpenseSheet space={space} initial={newExpense(hub.user.id)} onClose={() => setAdding(false)} /> : null}
      <SummaryCard
        icon="coin"
        tone="money"
        title={new Intl.DateTimeFormat(i18n.language, { month: 'long' }).format(new Date(`${monthOf(day)}-01T12:00:00`))}
        value={money(summary.total)}
        lines={monthLines.length ? monthLines : [t('money-card-nothing')]}
        onPress={() => onOpen('expenses')}
      />
      <SummaryCard
        icon="bill"
        tone="money"
        title={t('money-card-bills')}
        value={due.length ? t('money-card-bills-due', { count: due.length }) : t('money-card-bills-none')}
        lines={due.map((b) => `${b.name} · ${money(b.amount)} · ${formatDay(b.due, i18n.language)}`)}
        onPress={() => onOpen('bills')}
      />
      <SummaryCard
        icon="savings"
        tone="money"
        title={t('money-card-savings')}
        value={goals.length ? t('money-card-goals', { count: goals.length }) : t('money-card-goals-none')}
        lines={goals.map((g) => `${g.name} · ${g.percent} %`)}
        onPress={() => onOpen('savings')}
      />
      {people.length > 1 ? (
        <SummaryCard
          icon="owes"
          tone="money"
          title={t('money-owes')}
          lines={payments.length ? payments.map((p) => t('money-pays', { from: nameOf(p.from), to: nameOf(p.to), amount: money(p.cents) })) : [t('money-settled')]}
          onPress={() => onOpen('owes')}
        />
      ) : null}
      <RowsCard>
        <ListRow icon="coin" title={t('money-screen-expenses')} onPress={() => onOpen('expenses')} />
        <ListRow icon="budget" title={t('money-budgets')} onPress={() => onOpen('budgets')} />
        <ListRow icon="file" title={t('money-view-receipts')} onPress={() => onOpen('receipts')} />
        <ListRow icon="category" title={t('money-categories')} onPress={() => onOpen('categories')} />
      </RowsCard>
    </View>
  );
}
