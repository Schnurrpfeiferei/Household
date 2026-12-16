// One recipe: what it needs, how it goes, and the buttons to cook it or plan it at the bottom.
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { request } from '../../api/client';
import { useHub } from '../../data/hub';
import { exportFile, type ExportFormat } from '../../features/recipeFiles';
import { NUTRITION_KEYS, hasSections, stepStarts } from '../../features/recipes';
import { defaultSystem, showGroups, type UnitSystem } from '../../features/scaling';
import { addRecipe } from '../../features/shopping';
import type { Space } from '../../offline/collection';
import { saveText } from '../../platform/files';
import { useDock } from '../../ui/dock';
import { Button, Choice, IconButton, Text, colors, radius, space as gap, styles } from '../../ui/kit';
import { Confirm, Dialog, EmptyCard, RowsCard } from '../../ui/parts';
import { Cooking } from '../Cooking';
import { minutes } from './draft';

export function RecipeDetail({
  space,
  row: open,
  onEdit,
  onPlan,
  onGone,
}: {
  space: Space;
  row: string;
  onEdit: () => void;
  onPlan: () => void;
  onGone: () => void;
}) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const recipes = hub.recipes;
  const system = (hub.profile.unit_system as UnitSystem | null | undefined) ?? defaultSystem(hub.formatLocale);
  const [asking, setAsking] = useState(false);
  const [count, setCount] = useState<number | null>(null);
  const [exporting, setExporting] = useState(false);
  const [format, setFormat] = useState<ExportFormat>('json');
  const [listing, setListing] = useState<{ row: string; list: string } | null>(null);
  const [cooking, setCooking] = useState<string | null>(null);
  const [report, setReport] = useState<string | null>(null);
  const [more, setMore] = useState(false);
  const shown = recipes.find(open);

  useDock({
    actions: shown
      ? [
          { key: 'plan', label: t('recipes-plan'), icon: 'plan', onPress: onPlan },
          { key: 'cook', label: t('cooking-open'), icon: 'cook', primary: true, onPress: () => setCooking(open) },
        ]
      : [],
  });

  if (!shown) return <EmptyCard title={t('recipes-gone-title')} note={t('recipes-gone-note')} />;
  const servings = count ?? shown.servings ?? 0;
  const shownServings = count === null ? null : { row: open, count };
  const starts = stepStarts(shown.step_groups);
  const groupsShown = showGroups(shown, shown.servings != null ? servings : null, system);

  const doList = async () => {
    if (!listing) return;
    const { row, list } = listing;
    setListing(null);
    const recipe = recipes.target(row);
    const target = hub.shoppingLists.target(list);
    const result = await addRecipe(
      {
        list: target && 'server' in target ? target.server : null,
        recipe: recipe && 'server' in recipe ? recipe.server : null,
        servings: shownServings?.row === row ? shownServings.count : null,
        offline: hub.offline,
        language: i18n.language,
      },
      (path, body) => request<{ added: number; merged: number; skipped?: string[] }>('POST', path, body),
    );
    if (typeof result === 'string') return setReport(t(`shopping-recipe-${result}`));
    setReport(
      t('shopping-recipe-done', { added: result.added, merged: result.merged }) +
        (result.skipped.length ? ` ${t('shopping-recipe-skipped', { names: result.skipped.join(', ') })}` : ''),
    );
    hub.save();
  };

  const doExport = async () => {
    setExporting(false);
    const file = exportFile([shown], format);
    try {
      await saveText(file.name, file.mime, file.text);
      setReport(t('recipes-exported', { count: 1 }));
    } catch {
      setReport(t('recipes-export-failed'));
    }
  };

  return (
    <View style={{ gap: gap.s4 }}>
      <Confirm
        visible={asking}
        title={t('recipes-delete-title', { title: shown.title })}
        note={t('recipes-delete-note')}
        confirm={t('recipes-delete')}
        cancel={t('recipes-cancel')}
        onConfirm={() => {
          const target = recipes.target(open);
          if (target) recipes.remove(target);
          setAsking(false);
          hub.save();
          onGone();
        }}
        onClose={() => setAsking(false)}
      />
      <Dialog visible={exporting} title={t('recipes-export-heading')} onClose={() => setExporting(false)}>
        <Choice
          label={t('recipes-export-format')}
          value={format}
          options={[
            { value: 'json' as ExportFormat, label: t('recipes-export-json') },
            { value: 'markdown' as ExportFormat, label: t('recipes-export-markdown') },
            { value: 'schema' as ExportFormat, label: t('recipes-export-schema') },
          ]}
          onChange={setFormat}
        />
        <View style={styles.row}>
          <Button primary label={t('recipes-export')} onPress={() => void doExport()} />
          <Button outline label={t('recipes-cancel')} onPress={() => setExporting(false)} />
        </View>
      </Dialog>
      <Dialog visible={listing !== null} title={t('shopping-recipe-heading')} onClose={() => setListing(null)}>
        {listing ? (
          <>
            <Choice
              label={t('shopping-recipe-list')}
              value={listing.list}
              options={hub.shoppingLists.inSpace(space).map((l) => ({ value: l.id, label: l.name }))}
              onChange={(list) => setListing({ ...listing, list })}
            />
            <View style={styles.row}>
              <Button primary label={t('shopping-recipe-add')} onPress={() => void doList()} />
              <Button outline label={t('shopping-cancel')} onPress={() => setListing(null)} />
            </View>
          </>
        ) : null}
      </Dialog>
      {cooking === open ? <Cooking recipe={shown} onClose={() => setCooking(null)} /> : null}
      <Dialog visible={more} title={shown.title} onClose={() => setMore(false)}>
        <Button
          outline
          label={t('recipes-export')}
          a11y={t('recipes-export-named', { title: shown.title })}
          onPress={() => {
            setMore(false);
            setExporting(true);
          }}
        />
        <Button
          outline
          label={t('recipes-delete')}
          a11y={t('recipes-delete-named', { title: shown.title })}
          onPress={() => {
            setMore(false);
            setAsking(true);
          }}
        />
      </Dialog>
      {shown.description || minutes(shown, t) || shown.tags.length || shown.servings != null ? (
      <View style={{ backgroundColor: colors['recipes-wash'], borderRadius: radius.large, padding: gap.s5, gap: gap.s2 }}>
        {shown.description ? <Text style={styles.note}>{shown.description}</Text> : null}
        {minutes(shown, t) ? <Text style={styles.meta}>{minutes(shown, t)}</Text> : null}
        {shown.tags.length ? <Text style={styles.meta}>{shown.tags.map((x) => t(`tag-${x}`)).join(' · ')}</Text> : null}
        {shown.servings != null ? (
          <View style={[styles.row, { alignItems: 'center' }]}>
            <Button small outline label="−" a11y={t('recipes-servings-less')} onPress={() => setCount(Math.max(1, servings - 1))} />
            <Text accessibilityLiveRegion="polite">{t('recipes-servings', { count: servings })}</Text>
            <Button small outline label="+" a11y={t('recipes-servings-more')} onPress={() => setCount(Math.min(1000, servings + 1))} />
            {servings !== shown.servings ? (
              <Button small outline label={t('recipes-servings-reset', { count: shown.servings })} onPress={() => setCount(null)} />
            ) : null}
          </View>
        ) : null}
      </View>
      ) : null}
      {report ? (
        <Text accessibilityRole="alert" style={styles.note}>
          {report}
        </Text>
      ) : null}
      <Text style={styles.label}>{t('recipes-ingredients')}</Text>
      {groupsShown.every((g) => g.ingredients.length === 0) ? (
        <Text style={styles.meta}>
          {t('recipes-no-ingredients')}{' '}
          <Text accessibilityRole="link" style={{ textDecorationLine: 'underline' }} onPress={onEdit}>
            {t('recipes-add-them')}
          </Text>
        </Text>
      ) : (
      <RowsCard>
        {groupsShown.map((g, gi) => (
          <View key={gi} style={{ gap: gap.s2 }}>
            {hasSections(shown.ingredient_groups) && g.name ? <Text style={styles.subheading}>{g.name}</Text> : null}
            {g.ingredients.map((i, ii) => (
              <Text key={ii}>
                {[i.amount || null, i.unit ? t(`unit-${i.unit}`) : null, i.name].filter(Boolean).join(' ')}
                {i.note ? ` (${i.note})` : ''}
              </Text>
            ))}
          </View>
        ))}
      </RowsCard>
      )}
      <Text style={styles.label}>{t('recipes-steps')}</Text>
      {shown.step_groups.every((g) => g.steps.length === 0) ? (
        <Text style={styles.meta}>
          {t('recipes-no-steps')}{' '}
          <Text accessibilityRole="link" style={{ textDecorationLine: 'underline' }} onPress={onEdit}>
            {t('recipes-add-them')}
          </Text>
        </Text>
      ) : (
      <RowsCard>
        {shown.step_groups.map((g, gi) => (
          <View key={gi} style={{ gap: gap.s2 }}>
            {hasSections(shown.step_groups) && g.name ? <Text style={styles.subheading}>{g.name}</Text> : null}
            {g.steps.map((s, si) => (
              <Text key={si}>{`${starts[gi] + si}. ${s}`}</Text>
            ))}
          </View>
        ))}
      </RowsCard>
      )}
      {shown.nutrition ? (
        <>
          <Text style={styles.label}>
            {shown.nutrition.estimated ? `${t('recipes-nutrition')} (${t('recipes-nutrition-estimated')})` : t('recipes-nutrition')}
          </Text>
          <Text style={styles.note}>
            {NUTRITION_KEYS.filter((k) => shown.nutrition?.[k] != null)
              .map((k) => `${t(`recipes-nutrition-${k}`)}: ${shown.nutrition?.[k]}`)
              .join(' · ')}
          </Text>
        </>
      ) : null}
      {shown.source ? <Text style={styles.meta}>{t('recipes-source', { source: shown.source })}</Text> : null}

      <View style={[styles.row, { alignItems: 'center' }]}>
        <View style={{ flex: 1 }}>
        <Button
          outline
          label={t('shopping-recipe-button')}
          a11y={t('shopping-recipe-button-named', { title: shown.title })}
          onPress={() => {
            const first = hub.shoppingLists.inSpace(space)[0];
            if (!first) return setReport(t('shopping-recipe-no-list'));
            setReport(null);
            setListing({ row: open, list: first.id });
          }}
        />
        </View>
        <IconButton icon="edit" label={t('recipes-edit-named', { title: shown.title })} onPress={onEdit} />
        <IconButton icon="more" label={t('recipes-more')} onPress={() => setMore(true)} />
      </View>
    </View>
  );
}
