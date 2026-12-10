// What every money screen needs: the space's currency, its people, and its categories (seeded on first use).
import AsyncStorage from '@react-native-async-storage/async-storage';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { request, type Member } from '../../api/client';
import { useHub } from '../../data/hub';
import { DEFAULT_CURRENCY, cachedCurrency, formatMoney, loadSeeded, rememberCurrency, saveSeeded, type Refusal } from '../../features/money';
import type { Space } from '../../offline/collection';

export const refusalKeys: Record<Refusal, string> = {
  name: 'error-money-name',
  amount: 'error-money-amount',
  day: 'error-money-day',
  note: 'error-money-note',
  category: 'error-money-category',
  split: 'error-money-split',
};

export function useMoneyBasics(space: Space) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const [currency, setCurrency] = useState(DEFAULT_CURRENCY);
  const spaceId = space.kind === 'household' ? space.id : null;
  const people: Member[] = space.kind === 'household' ? (hub.households.find((h) => h.id === space.id)?.members ?? []) : [];
  const nameOf = (id: number) => people.find((m) => m.id === id)?.name || t('money-someone');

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
      if (hub.expenseCategories.seed(space, (key) => t(`money-cat-${key}`), seeded)) {
        void saveSeeded(seeded, AsyncStorage);
        hub.save();
      }
    });
    return () => {
      live = false;
    };
  }, [spaceId]); // eslint-disable-line react-hooks/exhaustive-deps

  return {
    currency,
    setCurrency,
    people,
    nameOf,
    options: hub.expenseCategories.inSpace(space),
    money: (cents: number) => formatMoney(cents, currency, i18n.language),
  };
}
