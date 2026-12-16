// The categories of a space and its currency.
import AsyncStorage from '@react-native-async-storage/async-storage';
import { randomUUID } from 'expo-crypto';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { request } from '../../api/client';
import { useHub } from '../../data/hub';
import { CURRENCIES, rememberCurrency, type Refusal } from '../../features/money';
import type { Space } from '../../offline/collection';
import { BottomSheet, ListRow } from '../../ui/design';
import { useDock } from '../../ui/dock';
import { Button, Field, Text, space as gap, styles } from '../../ui/kit';
import { Confirm, Dialog, RowsCard } from '../../ui/parts';
import { refusalKeys, useMoneyBasics } from './basics';

export function CategoriesScreen({ space }: { space: Space }) {
  const { t } = useTranslation();
  const hub = useHub();
  const { expenseCategories: categories } = hub;
  const { currency, setCurrency, options } = useMoneyBasics(space);
  const [manage, setManage] = useState<{ row: string | null; name: string } | null>(null);
  const [removing, setRemoving] = useState<{ row: string; name: string } | null>(null);
  const [picking, setPicking] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [report, setReport] = useState<string | null>(null);
  const open = (m: { row: string | null; name: string }) => {
    setError(null);
    setManage(m);
  };
  useDock({ onAdd: () => open({ row: null, name: '' }), addLabel: t('money-category-add') });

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
      {manage ? (
        <BottomSheet
          visible
          title={manage.row === null ? t('money-category-add') : t('money-category-rename')}
          onClose={() => setManage(null)}
          closeLabel={t('action-close')}
          error={error}
          footer={
            <View style={{ flexDirection: 'row', gap: gap.s2 }}>
              {manage.row !== null ? (
                <Button
                  label={t('money-category-delete')}
                  a11y={t('money-category-delete-named', { name: manage.name })}
                  onPress={() => {
                    const row = manage.row as string;
                    setManage(null);
                    setRemoving({ row, name: options.find((o) => o.id === row)?.name ?? manage.name });
                  }}
                />
              ) : null}
              <View style={{ flex: 1 }}>
                <Button primary label={t('money-save')} onPress={saveCategory} />
              </View>
            </View>
          }
        >
          <Field label={t('money-category-name')} value={manage.name} autoFocus onChangeText={(name) => setManage({ ...manage, name })} onSubmitEditing={saveCategory} />
        </BottomSheet>
      ) : null}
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
          setRemoving(null);
          hub.save();
        }}
        onClose={() => setRemoving(null)}
      />
      {report ? (
        <Text accessibilityRole="alert" style={styles.note}>
          {report}
        </Text>
      ) : null}
      {/* A plain list: tapping a category opens its sheet with rename and delete (#221). */}
      <RowsCard>
        {options.map((c) => (
          <ListRow key={c.id} title={c.name} onPress={() => open({ row: c.id, name: c.name })} />
        ))}
        <ListRow icon="coin" title={t('money-currency-open', { currency })} onPress={() => setPicking(true)} />
      </RowsCard>
    </View>
  );
}
