// One creature of the collection: its element, level, experience, stats and
// the companion switch. All numbers come from the server; nothing here
// computes a level or a stat.

import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, View } from 'react-native';

import { useHub } from '../data/hub';
import {
  RARITY_COLOR,
  STAT_KEYS,
  creatureTextKey,
  experienceRatio,
  isMaxed,
  type Creature,
} from '../features/quests';
import { CreatureArt } from '../ui/CreatureArt';
import { ElementBadge } from '../ui/ElementIcon';
import { Button, Text, colors, radius, space, styles } from '../ui/kit';
import { Chip, Dialog, ProgressBar } from '../ui/parts';
import { BoostDialog } from './BoostDialog';

export function CreatureDetail({ creature, onClose }: { creature: Creature; onClose: () => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const [failed, setFailed] = useState(false);
  const [busy, setBusy] = useState(false);
  const [boosting, setBoosting] = useState(false);
  const name = t(creatureTextKey(creature.species));
  const maxed = isMaxed(creature);

  const toggle = async () => {
    setBusy(true);
    setFailed(false);
    try {
      await hub.rewards.setCompanion(creature.companion ? null : creature.species);
      hub.changed();
    } catch {
      setFailed(true);
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog visible title={name} error={failed ? t('companion-error') : null} onClose={onClose}>
      <View style={{ alignItems: 'center', gap: space.s2 }}>
        <CreatureArt species={creature.species} rarity={creature.rarity} size={140} />
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3 }}>
          <Chip label={t(`rarity-${creature.rarity}`)} tone="#1d1b18" wash={`${RARITY_COLOR[creature.rarity]}55`} />
          <ElementBadge element={creature.element} />
        </View>
      </View>

      <View style={{ gap: space.s1 }} accessible accessibilityLabel={`${t('creature-level', { level: creature.level })}. ${maxed ? t('creature-maxed') : t('creature-experience', { current: creature.experience, next: creature.next_level_experience })}`}>
        <Text style={styles.label}>{t('creature-level', { level: creature.level })}</Text>
        <ProgressBar ratio={experienceRatio(creature)} done={maxed} />
        <Text style={styles.note}>
          {maxed ? t('creature-maxed') : t('creature-experience', { current: creature.experience, next: creature.next_level_experience })}
        </Text>
      </View>

      <View style={{ gap: space.s2 }}>
        <Text style={styles.label}>{t('creature-stats')}</Text>
        {STAT_KEYS.map((key) => (
          <View key={key} style={{ flexDirection: 'row', justifyContent: 'space-between' }} accessible accessibilityLabel={`${t(`stat-${key}`)}: ${creature.stats[key]}${creature.bonus[key] > 0 ? `, ${t('creature-bonus', { count: creature.bonus[key] })}` : ''}`}>
            <Text>{t(`stat-${key}`)}</Text>
            <Text style={styles.label}>
              {creature.stats[key]}
              {creature.bonus[key] > 0 ? ` (${t('creature-bonus', { count: creature.bonus[key] })})` : ''}
            </Text>
          </View>
        ))}
      </View>

      <Pressable
        accessibilityRole="switch"
        accessibilityState={{ checked: creature.companion, disabled: busy }}
        accessibilityLabel={t('companion-switch')}
        accessibilityHint={t('companion-hint')}
        disabled={busy}
        onPress={() => void toggle()}
        style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3, minHeight: 48 }}
      >
        <View
          style={{
            width: 48,
            height: 28,
            borderRadius: radius.pill,
            backgroundColor: creature.companion ? colors.money : colors.sunken,
            padding: 3,
            alignItems: creature.companion ? 'flex-end' : 'flex-start',
          }}
        >
          <View style={{ width: 22, height: 22, borderRadius: 11, backgroundColor: '#fff' }} />
        </View>
        <View style={{ flex: 1 }}>
          <Text style={styles.label}>{t('companion-switch')}</Text>
          <Text style={styles.note}>{t('companion-hint')}</Text>
        </View>
      </Pressable>
      <Button label={t('creature-use-boost')} onPress={() => setBoosting(true)} />
      {boosting ? <BoostDialog creature={creature.species} onClose={() => setBoosting(false)} /> : null}
      <Button label={t('action-dismiss')} onPress={onClose} />
    </Dialog>
  );
}
