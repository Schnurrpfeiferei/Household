// The component gallery (development builds only): every colour with its
// contrast, the type scale and each building block of ui/design.tsx, so they
// can be checked in both themes, with a screen reader and at large text sizes.

import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { personal } from '../offline/collection';
import { colorOf, contrast, pairs } from '../ui/contrast';
import { BottomActions, BottomSheet, ChipFilter, EmptyState, Fab, ListRow, SpaceChip, SummaryCard, TabBar, TimelineRow, useToast } from '../ui/design';
import { Button, Card, Field, Icon, Text, colors, space, styles } from '../ui/kit';
import tokens from '../ui/tokens.json';

export function Gallery() {
  const { t } = useTranslation();
  const toast = useToast();
  const [tab, setTab] = useState('today');
  const [chip, setChip] = useState<'all' | 'open' | 'done'>('all');
  const [done, setDone] = useState(false);
  const [sheet, setSheet] = useState(false);
  const scheme = colors.paper === tokens.colors.paper.dark ? 'dark' : 'light';
  const sample = t('gallery-sample');

  return (
    <View style={{ gap: space.s5 }}>
      <Text style={styles.note}>{t('gallery-note')}</Text>

      <Text accessibilityRole="header" style={styles.subheading}>{t('gallery-colours')}</Text>
      <Card>
        {pairs().map((p) => {
          const ratio = contrast(colorOf(p.fg, scheme), colorOf(p.bg, scheme));
          return (
            <View key={`${p.fg}-${p.bg}`} style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3 }}>
              <View style={{ paddingHorizontal: space.s3, paddingVertical: space.s1, borderRadius: 8, backgroundColor: colorOf(p.bg, scheme) }}>
                <Text style={{ color: colorOf(p.fg, scheme), fontWeight: '600' }}>Aa</Text>
              </View>
              <Text style={[styles.meta, { flex: 1 }]}>{`${p.fg} / ${p.bg}`}</Text>
              <Text style={[styles.meta, { color: ratio >= p.min ? colors.ink : colors.danger }]}>{`${ratio.toFixed(1)} : 1`}</Text>
            </View>
          );
        })}
      </Card>

      <Text accessibilityRole="header" style={styles.subheading}>{t('gallery-type')}</Text>
      <Card>
        <Text style={styles.display}>{sample}</Text>
        <Text style={styles.heading}>{sample}</Text>
        <Text style={styles.subheading}>{sample}</Text>
        <Text>{sample}</Text>
        <Text style={styles.label}>{sample}</Text>
        <Text style={styles.meta}>{sample}</Text>
        <Text style={styles.note}>{sample}</Text>
      </Card>

      <Text accessibilityRole="header" style={styles.subheading}>{t('gallery-icons')}</Text>
      <Card>
        <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: space.s3 }}>
          {(Object.keys(tokens.icons) as (keyof typeof tokens.icons)[]).map((name) => (
            <View key={name} accessible accessibilityLabel={name} style={{ alignItems: 'center', width: 64, gap: 2 }}>
              <Icon name={name} />
              <Text style={[styles.meta, { fontSize: 10 }]}>{name}</Text>
            </View>
          ))}
        </View>
      </Card>

      <Text accessibilityRole="header" style={styles.subheading}>{t('gallery-components')}</Text>
      <TabBar
        label={t('nav-areas')}
        tabs={[
          { key: 'today', icon: 'today', label: t('area-today') },
          { key: 'kitchen', icon: 'kitchen', label: t('area-kitchen') },
          { key: 'money', icon: 'money', label: t('area-money') },
          { key: 'world', icon: 'world', label: t('area-world'), dot: true },
        ]}
        current={tab}
        onTab={setTab}
        onAdd={() => setSheet(true)}
        addLabel={t('nav-add')}
      />
      <Card>
        <SpaceChip name={t('space-personal')} space={personal} />
        <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: space.s2 }}>
          {[1, 2, 3, 4, 5, 6].map((id) => (
            <SpaceChip key={id} name={`${t('gallery-household')} ${id}`} space={{ kind: 'household', id }} />
          ))}
        </View>
      </Card>
      <Card gap={0}>
        <TimelineRow kind="task" time="08:00" title={sample} meta={t('gallery-meta')} done={done} onTick={() => {
          setDone(!done);
          toast({ message: t('gallery-ticked'), undo: { label: t('action-undo'), onPress: () => setDone(done) } });
        }} />
        <TimelineRow kind="meal" time="12:30" title={sample} action={{ label: t('today-cook'), onPress: () => undefined }} />
        <TimelineRow kind="bill" title={sample} meta={t('gallery-meta')} late action={{ label: t('today-pay'), onPress: () => undefined }} />
        <TimelineRow kind="event" time="19:00" title={sample} chip={<SpaceChip compact name={t('gallery-household')} space={{ kind: 'household', id: 2 }} />} />
        <TimelineRow kind="routine" title={sample} action={{ label: t('today-start'), onPress: () => undefined }} />
      </Card>
      <ChipFilter
        label={t('gallery-filter')}
        value={chip}
        options={[
          { value: 'all', label: t('money-all') },
          { value: 'open', label: t('gallery-open') },
          { value: 'done', label: t('gallery-done') },
        ]}
        onChange={setChip}
      />
      <SummaryCard icon="money" tone="money" title={t('area-money')} value="412,00 €" lines={[t('gallery-meta'), t('gallery-meta')]} onPress={() => undefined} />
      <Card gap={0}>
        <ListRow icon="note" title={sample} meta={t('gallery-meta')} onPress={() => undefined} />
        <ListRow icon="calendar" title={sample} onPress={() => undefined} />
      </Card>
      <Card>
        <EmptyState icon="tasks" title={t('gallery-empty-title')} note={t('gallery-empty-note')} action={{ label: t('nav-add'), onPress: () => setSheet(true) }} />
      </Card>
      <BottomActions
        actions={[
          { key: 'a', label: t('kitchen-plan'), icon: 'plan', onPress: () => undefined },
          { key: 'b', label: t('kitchen-shopping'), icon: 'cart', onPress: () => undefined },
          { key: 'c', label: t('today-cook'), icon: 'cook', onPress: () => undefined, primary: true },
        ]}
      />
      <View style={{ height: 88 }}>
        <Fab label={t('nav-add')} onPress={() => setSheet(true)} />
      </View>
      <Button outline label={t('gallery-toast')} onPress={() => toast({ message: t('gallery-ticked'), undo: { label: t('action-undo'), onPress: () => undefined } })} />

      <BottomSheet visible={sheet} title={t('nav-add')} closeLabel={t('action-close')} onClose={() => setSheet(false)} footer={<Button primary label={t('quick-save')} onPress={() => setSheet(false)} />}>
        <Field label={sample} autoFocus />
        <Text style={styles.note}>{t('gallery-sheet-note')}</Text>
      </BottomSheet>
    </View>
  );
}
