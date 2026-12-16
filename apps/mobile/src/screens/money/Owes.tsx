// Who paid what this month in a household, and who owes whom over all expenses.
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { useHub } from '../../data/hub';
import { balances, monthOf, paidBy, settle } from '../../features/money';
import { today } from '../../features/text';
import type { Space } from '../../offline/collection';
import { Text, space as gap, styles } from '../../ui/kit';
import { EmptyCard, RowsCard } from '../../ui/parts';
import { useMoneyBasics } from './basics';

export function OwesScreen({ space }: { space: Space }) {
  const { t } = useTranslation();
  const hub = useHub();
  const { people, nameOf, money } = useMoneyBasics(space);
  if (people.length < 2) return <EmptyCard icon="owes" title={t('money-owes')} note={t('money-owes-alone')} />;
  const ids = people.map((m) => m.id);
  const payments = settle(balances(hub.expenses.all(space), ids));
  const paid = paidBy(hub.expenses.rows(space, monthOf(today()), { category: null, search: '' }, false), ids);
  return (
    <View style={{ gap: gap.s4 }}>
      <Text accessibilityRole="header" style={styles.subheading}>
        {t('money-paid-this-month')}
      </Text>
      <RowsCard>
        {paid.map((p) => (
          <View key={p.user} style={styles.row}>
            <Text style={styles.name}>{nameOf(p.user)}</Text>
            <Text style={styles.meta}>{money(p.cents)}</Text>
          </View>
        ))}
      </RowsCard>
      <Text accessibilityRole="header" style={styles.subheading}>
        {t('money-owes')}
      </Text>
      <RowsCard>
        {payments.length === 0 ? <Text style={styles.note}>{t('money-settled')}</Text> : null}
        {payments.map((p) => (
          <Text key={`${p.from}-${p.to}`} style={styles.name}>
            {t('money-pays', { from: nameOf(p.from), to: nameOf(p.to), amount: money(p.cents) })}
          </Text>
        ))}
      </RowsCard>
    </View>
  );
}
