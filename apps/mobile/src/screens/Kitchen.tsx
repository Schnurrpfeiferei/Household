// The Kitchen start (#155): this week's meals, what is on the shopping list,
// the pantry and the recipes, each a card that opens its own screen; Plan,
// Shop and Cook at the bottom. The flow is choose, buy, cook.

import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { useHub } from '../data/hub';
import { weekDays, weekStart, type MealRow } from '../features/meals';
import { formatWeekday, today as todayOf } from '../features/text';
import { sameSpace, type Space } from '../offline/collection';
import { useDock } from '../ui/dock';
import { SummaryCard } from '../ui/design';
import { space as gap } from '../ui/kit';
import { SyncNotice } from '../ui/SyncNotice';
import { Cooking } from './Cooking';

export type KitchenPlace = 'plan' | 'shopping' | 'pantry' | 'recipes';

/** The meals of the space in the week of `day`, from every plan. */
export function weekMeals(hub: ReturnType<typeof useHub>, space: Space, day: string): MealRow[] {
  const days = weekDays(weekStart(day));
  return hub.mealPlans
    .inSpace(space)
    .flatMap((p) => hub.meals.rows(p.id, hub.offline))
    .filter((m) => days.includes(m.day))
    .sort((a, b) => a.day.localeCompare(b.day));
}

export function KitchenScreen({ space, onOpen }: { space: Space; onOpen: (place: KitchenPlace, params?: Record<string, string>) => void }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const today = todayOf();
  const [cooking, setCooking] = useState<string | null>(null);

  const meals = weekMeals(hub, space, today);
  const upcoming = meals.filter((m) => m.day >= today);
  const byDay = new Map<string, string[]>();
  for (const m of upcoming) byDay.set(m.day, [...(byDay.get(m.day) ?? []), m.title]);
  const mealLines = [...byDay.entries()].slice(0, 3).map(([d, titles]) => `${formatWeekday(d, i18n.language, true)}: ${titles.join(', ')}`);

  const lists = hub.shoppingItems.withOpen().filter((l) => sameSpace(l.space, space));
  const open = lists.reduce((n, l) => n + l.open, 0);
  const recipes = hub.recipes.rows(space, { search: '', meal: null, tags: [], sort: 'az' }, false).total;
  const todays = meals.filter((m) => m.day === today);

  /** Cook: today's first meal, or the recipes to choose one. */
  const cook = () => {
    const meal = todays[0];
    if (meal && hub.recipes.find(meal.recipe)) setCooking(meal.recipe);
    else onOpen('recipes');
  };

  useDock({
    actions: [
      { key: 'plan', label: t('kitchen-plan'), icon: 'plan', onPress: () => onOpen('plan') },
      { key: 'shop', label: t('kitchen-shop'), icon: 'cart', onPress: () => onOpen('shopping', lists[0] ? { list: lists[0].id } : undefined) },
      { key: 'cook', label: t('today-cook'), icon: 'cook', primary: true, onPress: cook },
    ],
  });

  const recipe = cooking ? hub.recipes.find(cooking) : null;

  return (
    <View style={{ gap: gap.s3 }}>
      <SyncNotice />
      <SummaryCard
        icon="plan"
        tone="recipes"
        title={t('kitchen-week')}
        value={upcoming.length ? t('kitchen-week-count', { count: upcoming.length }) : t('kitchen-week-empty')}
        lines={mealLines.length ? mealLines : [t('kitchen-week-hint')]}
        onPress={() => onOpen('plan')}
      />
      <SummaryCard
        icon="cart"
        tone="money"
        title={t('kitchen-shopping')}
        value={open ? t('kitchen-to-buy', { count: open }) : t('kitchen-nothing-to-buy')}
        lines={lists.slice(0, 3).map((l) => t('shopping-today-line', { name: l.name, count: l.open }))}
        onPress={() => onOpen('shopping', lists[0] ? { list: lists[0].id } : undefined)}
      />
      <SummaryCard icon="pantry" tone="cooking" title={t('kitchen-pantry')} lines={[t('kitchen-pantry-note')]} onPress={() => onOpen('pantry')} />
      <SummaryCard icon="recipes" tone="home" title={t('kitchen-recipes')} value={t('kitchen-recipe-count', { count: recipes })} lines={todays.length ? [t('kitchen-today-meal', { title: todays.map((m) => m.title).join(', ') })] : []} onPress={() => onOpen('recipes')} />
      {recipe ? <Cooking recipe={recipe} onClose={() => setCooking(null)} /> : null}
    </View>
  );
}
