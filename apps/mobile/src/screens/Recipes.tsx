// The recipe library: search, meal and tag filters, and the recipes as a grid. A recipe, the editor and the import open
// on their own (screens/recipes/).
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, View, useWindowDimensions } from 'react-native';

import { useHub } from '../data/hub';
import { exportFile, type ExportFormat } from '../features/recipeFiles';
import { MEALS, type Sort } from '../features/recipes';
import { clearLink, useSharedLink } from '../features/sharedLink';
import type { Space } from '../offline/collection';
import { saveText } from '../platform/files';
import { useDock } from '../ui/dock';
import { Button, Choice, Icon, Text, colors, radius, space as gap, styles } from '../ui/kit';
import { Dialog, EmptyCard } from '../ui/parts';
import { SyncNotice } from '../ui/SyncNotice';
import { ImportSheet } from './recipes/ImportSheet';
import { keep } from './recipes/draftStore';

const SORTS: Sort[] = ['newest', 'az', 'quickest'];

export function RecipesScreen({ space, onOpen, onEdit }: { space: Space; onOpen: (row: string) => void; onEdit: (row: string | null) => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const recipes = hub.recipes;
  const { width } = useWindowDimensions();
  const [tags, setTags] = useState<string[]>([]);
  const [sort, setSort] = useState<Sort>('newest');
  const [importing, setImporting] = useState<{ link: string } | null>(null);
  const [exporting, setExporting] = useState(false);
  const [format, setFormat] = useState<ExportFormat>('json');
  const [report, setReport] = useState<string | null>(null);

  // A link that was shared to the app opens the import with it filled in.
  const sharedLink = useSharedLink();
  useEffect(() => {
    if (!sharedLink) return;
    setImporting({ link: sharedLink });
    clearLink();
  }, [sharedLink]);

  const base = recipes.rows(space, { search: '', meal: null, tags, sort }, false);
  const { search, filter } = useDock({
    searchLabel: t('recipes-search'),
    filterLabel: t('recipes-meals'),
    filters: [
      { value: 'all', label: `${t('recipes-meal-all')} (${base.counts.all})` },
      ...MEALS.map((m) => ({ value: m, label: `${t(`tag-${m}`)} (${base.counts[m] ?? 0})` })),
    ],
    actions: [
      { key: 'import', label: t('recipes-import-open'), icon: 'link', onPress: () => setImporting({ link: '' }) },
      { key: 'add', label: t('recipes-add'), icon: 'plus', primary: true, onPress: () => onEdit(null) },
    ],
  });
  const meal = filter && filter !== 'all' ? filter : null;
  const { rows, total } = recipes.rows(space, { search, meal, tags, sort }, hub.offline);
  const tagsInUse = [...new Set(recipes.rows(space, { search: '', meal: null, tags: [], sort }, false).rows.flatMap((r) => r.recipe.tags))].filter(
    (x) => !MEALS.includes(x),
  );
  const columns = width >= 900 ? 3 : width >= 360 ? 2 : 1;

  const doExport = async () => {
    setExporting(false);
    const chosen = recipes.rows(space, { search: '', meal: null, tags: [], sort: 'az' }, false).rows.map((r) => r.recipe);
    if (chosen.length === 0) return setReport(t('recipes-export-none'));
    const file = exportFile(chosen, format);
    try {
      await saveText(file.name, file.mime, file.text);
      setReport(t('recipes-exported', { count: chosen.length }));
    } catch {
      setReport(t('recipes-export-failed'));
    }
  };

  return (
    <View style={{ gap: gap.s4 }}>
      <SyncNotice />
      {importing ? (
        <ImportSheet
          space={space}
          link={importing.link}
          onClose={() => setImporting(null)}
          onDraft={(draft) => {
            setImporting(null);
            keep({ draft, step: 0 });
            onEdit(null);
          }}
          onReport={(text) => {
            setImporting(null);
            setReport(text);
          }}
        />
      ) : null}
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
      {report ? <Text accessibilityRole="alert" style={styles.note}>{report}</Text> : null}
      {/* One line: how many, and the sort as a single chip that cycles (#218). */}
      {total > 0 ? (
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: gap.s2 }}>
          <Text style={[styles.meta, { flex: 1 }]}>{t('kitchen-recipe-count', { count: rows.length })}</Text>
          <Pressable
            accessibilityRole="button"
            accessibilityLabel={`${t('recipes-sort')}: ${t(`recipes-sort-${sort}`)}`}
            onPress={() => setSort(SORTS[(SORTS.indexOf(sort) + 1) % SORTS.length])}
            hitSlop={8}
            style={({ pressed }) => ({ flexDirection: 'row', alignItems: 'center', gap: gap.s1, minHeight: 32, paddingHorizontal: gap.s3, borderRadius: radius.pill, backgroundColor: colors.sunken, transform: [{ scale: pressed ? 0.96 : 1 }] })}
          >
            <Icon name="filter" size={14} color={colors['ink-soft']} />
            <Text style={[styles.label, { color: colors.ink }]}>{t(`recipes-sort-${sort}`)}</Text>
          </Pressable>
        </View>
      ) : null}
      {tagsInUse.length ? (
        <View style={[styles.row, { flexWrap: 'wrap' }]}>
          {tagsInUse.map((tag) => (
            <Button
              key={tag}
              small
              outline={!tags.includes(tag)}
              label={t(`tag-${tag}`)}
              a11y={t(tags.includes(tag) ? 'recipes-filter-remove' : 'recipes-filter-add', { tag: t(`tag-${tag}`) })}
              onPress={() => setTags(tags.includes(tag) ? tags.filter((x) => x !== tag) : [...tags, tag])}
            />
          ))}
        </View>
      ) : null}
      {rows.length === 0 ? (
        total === 0 ? (
          <EmptyCard icon="recipes" title={t('recipes-empty-title')} note={t('recipes-empty-note')} />
        ) : (
          <EmptyCard icon="search" title={t('recipes-no-match-title')} note={t('recipes-no-match-note')} />
        )
      ) : (
        <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: gap.s3 }}>
          {rows.map((r) => (
            <Pressable
              key={r.id}
              accessibilityRole="button"
              accessibilityLabel={t('recipes-open-named', { title: r.recipe.title })}
              onPress={() => onOpen(r.id)}
              style={({ pressed }) => ({
                flexBasis: `${100 / columns - 4}%`,
                flexGrow: 1,
                minHeight: 112,
                padding: gap.s4,
                gap: gap.s2,
                borderRadius: radius.medium,
                backgroundColor: colors['recipes-wash'],
                opacity: pressed ? 0.8 : 1,
              })}
            >
              <Text style={styles.subheading} numberOfLines={2}>
                {r.recipe.title}
              </Text>
              <Text style={styles.meta}>
                {[r.recipe.servings != null ? t('recipes-servings', { count: r.recipe.servings }) : null, r.total != null ? t('recipes-total', { count: r.total }) : null]
                  .filter(Boolean)
                  .join(' · ')}
              </Text>
              {r.waiting ? <Text style={styles.meta}>{t('tasks-waiting')}</Text> : null}
            </Pressable>
          ))}
        </View>
      )}
      {/* Export and sorting need recipes; an empty library shows only how to start (#198). */}
      {total > 0 ? (
        <Pressable accessibilityRole="button" onPress={() => setExporting(true)} hitSlop={10} style={{ alignSelf: 'center', paddingVertical: gap.s2 }}>
          <Text style={[styles.label, { color: colors['ink-soft'], textDecorationLine: 'underline' }]}>{t('recipes-export-all')}</Text>
        </Pressable>
      ) : null}
    </View>
  );
}
