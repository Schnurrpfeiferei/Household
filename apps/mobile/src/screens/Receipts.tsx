// Receipts typed in from the till slip: items, categories, a photo; then made into expenses.

import AsyncStorage from '@react-native-async-storage/async-storage';
import { randomUUID } from 'expo-crypto';
import * as ImagePicker from 'expo-image-picker';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { upload } from '../api/client';
import { useHub } from '../data/hub';
import { uploadPath } from '../features/documents';
import { cachedCurrency, formatMoney, DEFAULT_CURRENCY, type Split } from '../features/money';
import { signedToInput, type ItemInput, type Refusal } from '../features/receipts';
import { formatDay, today } from '../features/text';
import type { Space } from '../offline/collection';
import { Button, Choice, Field, Text, space as gap, styles } from '../ui/kit';
import { useDock } from '../ui/dock';
import { Dialog, EmptyCard, RowsCard } from '../ui/parts';
import { SyncNotice } from '../ui/SyncNotice';

const refusalKeys: Record<Refusal, string> = {
  shop: 'receipts-error-shop',
  amount: 'error-money-amount',
  day: 'error-money-day',
  item: 'receipts-error-item',
  category: 'error-money-category',
  items: 'receipts-error-items',
  mismatch: 'receipts-error-mismatch',
  done: 'receipts-error-done',
  split: 'error-money-split',
  gone: 'receipts-error-gone',
};

interface Draft {
  row: string | null;
  shop: string;
  day: string;
  total: string;
  items: ItemInput[];
  photo: number | null;
}

interface Converting {
  row: string;
  payer: number;
  split: string;
  fallback: string;
}

export function ReceiptsView({ space }: { space: Space }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const { receipts, expenses, expenseCategories: categories } = hub;
  const [draft, setDraft] = useState<Draft | null>(null);
  const [converting, setConverting] = useState<Converting | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [currency, setCurrency] = useState(DEFAULT_CURRENCY);
  const spaceId = space.kind === 'household' ? space.id : null;
  useEffect(() => {
    void cachedCurrency(space, AsyncStorage).then(setCurrency);
  }, [spaceId]); // eslint-disable-line react-hooks/exhaustive-deps

  const people = space.kind === 'household' ? (hub.households.find((h) => h.id === spaceId)?.members ?? []) : [];
  const rows = receipts.rows(space, hub.offline);
  const options = categories.inSpace(space);
  const money = (cents: number) => formatMoney(cents, currency, i18n.language);
  const categoryOptions = [{ value: '', label: t('money-no-category') }, ...options.map((c) => ({ value: c.id, label: c.name }))];

  useDock({ onAdd: () => { setError(null); setDraft({ row: null, shop: '', day: today(), total: '', items: [], photo: null }); }, addLabel: t('receipts-add') });

  const close = () => {
    setDraft(null);
    setConverting(null);
    setError(null);
  };

  const save = () => {
    if (!draft) return;
    const input = { shop: draft.shop, day: draft.day, total: draft.total, items: draft.items, photo: draft.photo };
    let refusal: Refusal | null;
    if (draft.row === null) refusal = receipts.add(space, input, randomUUID());
    else {
      const target = receipts.target(draft.row);
      refusal = target ? receipts.edit(target, input) : 'gone';
    }
    if (refusal) return setError(t(refusalKeys[refusal]));
    close();
    hub.save();
  };

  /** The photo goes to the server at once (online only); its document id is kept on the receipt. */
  const attach = async () => {
    if (!draft) return;
    setError(null);
    try {
      const result = await ImagePicker.launchCameraAsync({ mediaTypes: ['images'], quality: 0.8 });
      const a = result.canceled ? null : result.assets[0];
      if (!a) return;
      const blob = await (await fetch(a.uri)).blob();
      const name = a.fileName ?? `receipt-${Date.now()}.jpg`;
      const doc = await upload<{ id: number }>(uploadPath(name, space, null), blob, (a.mimeType ?? blob.type).split(';')[0]);
      setDraft((d) => (d ? { ...d, photo: doc.id } : d));
    } catch {
      setError(t('receipts-error-photo'));
    }
  };

  const confirmConvert = () => {
    if (!converting) return;
    let split: Split | null = null;
    if (converting.split === 'equal' || converting.split === 'others') split = { kind: converting.split };
    const refusal = receipts.convert(
      converting.row,
      { payer: space.kind === 'household' ? converting.payer : null, split, fallback: converting.fallback || null },
      expenses,
    );
    if (refusal) return setError(t(refusalKeys[refusal]));
    close();
    hub.save();
  };

  const setItem = (i: number, patch: Partial<ItemInput>) => draft && setDraft({ ...draft, items: draft.items.map((it, n) => (n === i ? { ...it, ...patch } : it)) });

  return (
    <View style={{ gap: gap.s4 }}>
      <SyncNotice />
      <Dialog visible={draft !== null} title={draft?.row === null ? t('receipts-add') : t('money-change')} error={error} onClose={close}>
        {draft ? (
          <>
            <Field label={t('receipts-field-shop')} value={draft.shop} onChangeText={(shop) => setDraft({ ...draft, shop })} />
            <Field label={t('bills-field-paid-day')} value={draft.day} autoCapitalize="none" onChangeText={(day) => setDraft({ ...draft, day })} />
            <Field label={t('receipts-field-total', { currency })} value={draft.total} keyboardType="decimal-pad" onChangeText={(total) => setDraft({ ...draft, total })} />
            {draft.items.map((it, i) => (
              <View key={i} style={{ gap: gap.s2 }}>
                <Field label={t('receipts-field-item', { n: i + 1 })} value={it.name} onChangeText={(name) => setItem(i, { name })} />
                <Field label={t('receipts-field-item-amount', { currency })} value={it.amount} keyboardType="numbers-and-punctuation" onChangeText={(amount) => setItem(i, { amount })} />
                <Choice label={t('money-field-category')} value={it.categoryRow ?? ''} options={categoryOptions} onChange={(c) => setItem(i, { categoryRow: c || null })} />
                <Button small outline label={t('money-remove')} a11y={t('receipts-item-remove', { n: i + 1 })} onPress={() => setDraft({ ...draft, items: draft.items.filter((_, n) => n !== i) })} />
              </View>
            ))}
            <View style={[styles.row, { flexWrap: 'wrap' }]}>
              <Button outline label={t('receipts-item-add')} onPress={() => setDraft({ ...draft, items: [...draft.items, { name: '', amount: '', categoryRow: null }] })} />
              <Button outline label={draft.photo === null ? t('receipts-photo-add') : t('receipts-photo-replace')} onPress={() => void attach()} />
            </View>
            {draft.photo !== null ? <Text style={styles.meta}>{t('receipts-photo-attached')}</Text> : null}
            <View style={styles.row}>
              <Button primary label={t('money-save')} onPress={save} />
              <Button outline label={t('money-cancel')} onPress={close} />
            </View>
          </>
        ) : null}
      </Dialog>
      <Dialog visible={converting !== null} title={t('receipts-convert')} error={error} onClose={close}>
        {converting ? (
          <>
            <Text style={styles.meta}>{t('receipts-convert-note')}</Text>
            <Choice label={t('receipts-fallback')} value={converting.fallback} options={categoryOptions} onChange={(fallback) => setConverting({ ...converting, fallback })} />
            {people.length > 0 ? (
              <>
                <Choice label={t('money-field-payer')} value={converting.payer} options={people.map((m) => ({ value: m.id, label: m.name || t('money-someone') }))} onChange={(payer) => setConverting({ ...converting, payer })} />
                <Choice
                  label={t('money-field-split')}
                  value={converting.split}
                  options={[
                    { value: 'none', label: t('money-split-none') },
                    { value: 'equal', label: t('money-split-equal') },
                    { value: 'others', label: t('money-split-others') },
                  ]}
                  onChange={(split) => setConverting({ ...converting, split })}
                />
              </>
            ) : null}
            <View style={styles.row}>
              <Button primary label={t('receipts-convert')} onPress={confirmConvert} />
              <Button outline label={t('money-cancel')} onPress={close} />
            </View>
          </>
        ) : null}
      </Dialog>

      {rows.length === 0 ? (
        <EmptyCard title={t('receipts-empty-title')} note={t('receipts-empty-note')} />
      ) : (
        <RowsCard>
          {rows.map((r) => (
            <View key={r.id} style={{ gap: gap.s2 }}>
              <Text style={styles.name}>{`${r.shop} · ${money(r.total)}`}</Text>
              <Text style={styles.meta}>{`${formatDay(r.day, i18n.language)} · ${t('receipts-items', { count: r.items.length })}${r.photo !== null ? ` · ${t('receipts-photo-attached')}` : ''}`}</Text>
              {r.converted ? <Text style={styles.meta}>{t('receipts-converted')}</Text> : null}
              {!r.converted && r.items.length > 0 && r.difference !== 0 ? (
                <Text style={styles.meta}>{t(r.difference > 0 ? 'receipts-difference-less' : 'receipts-difference-more', { amount: money(Math.abs(r.difference)) })}</Text>
              ) : null}
              {r.waiting ? <Text style={styles.meta}>{t('tasks-waiting')}</Text> : null}
              <View style={[styles.row, { flexWrap: 'wrap' }]}>
                {!r.converted ? (
                  <>
                    {r.items.length > 0 && r.difference !== 0 ? (
                      <Button
                        small
                        label={t('receipts-use-sum', { amount: money(r.sum) })}
                        onPress={() => {
                          const target = receipts.target(r.id);
                          const refusal = target ? receipts.useItemSum(target) : 'gone';
                          if (refusal) setError(t(refusalKeys[refusal]));
                          else hub.save();
                        }}
                      />
                    ) : (
                      <Button small primary label={t('receipts-convert')} a11y={t('receipts-convert-named', { name: r.shop })} onPress={() => { setError(null); setConverting({ row: r.id, payer: hub.user.id, split: 'none', fallback: '' }); }} />
                    )}
                    <Button
                      small
                      label={t('money-change')}
                      a11y={t('receipts-change-named', { name: r.shop })}
                      onPress={() => {
                        setError(null);
                        setDraft({
                          row: r.id,
                          shop: r.shop,
                          day: r.day,
                          total: signedToInput(r.total),
                          items: r.items.map((i) => ({ name: i.name, amount: signedToInput(i.amount), categoryRow: i.category })),
                          photo: r.photo,
                        });
                      }}
                    />
                  </>
                ) : null}
                <Button
                  small
                  label={t('money-remove')}
                  a11y={t('receipts-remove-named', { name: r.shop })}
                  onPress={() => {
                    const target = receipts.target(r.id);
                    if (target) {
                      receipts.remove(target);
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
