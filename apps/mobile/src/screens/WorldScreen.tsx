// The World (#182): reached from the avatar menu, with one tab each for the village, quests, items, creatures and
// chests. A fun extra next to the household's jobs, not one of them.
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View, useWindowDimensions } from 'react-native';

import { useHub } from '../data/hub';
import { ChipFilter } from '../ui/design';
import { space } from '../ui/kit';
import { VILLAGE, type Place } from '../world/map';
import { WorldView } from '../world/WorldView';
import { AvatarCard } from './AvatarEditor';
import { RewardsScreen, type RewardsTab } from './Rewards';

export type WorldTab = 'world' | RewardsTab;
export const WORLD_TABS: WorldTab[] = ['world', 'quests', 'items', 'creatures', 'chests'];

export function WorldScreen({ initialTab, onPlace, onAvatar }: { initialTab?: string; onPlace: (place: Exclude<Place['key'], 'chest'>) => void; onAvatar: () => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const { height } = useWindowDimensions();
  const [tab, setTab] = useState<WorldTab>(WORLD_TABS.includes(initialTab as WorldTab) ? (initialTab as WorldTab) : 'world');
  const [openChests, setOpenChests] = useState(0);
  const { rewards } = hub;

  // The village shows waiting chests and collected creatures, so they load here too.
  useEffect(() => {
    void rewards.load().then(() => hub.changed());
    void rewards.loadCreatures().then(() => hub.changed());
    void hub.avatar.load().then(() => hub.changed());
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  const label = (k: WorldTab) =>
    k === 'world' ? t('area-world') : k === 'chests' && rewards.chests.length ? `${t('rewards-tab-chests')} (${rewards.chests.length})` : t(`rewards-tab-${k}`);

  return (
    <View style={{ gap: space.s4 }}>
      <ChipFilter<WorldTab> label={t('rewards-view')} value={tab} options={WORLD_TABS.map((k) => ({ value: k, label: label(k) }))} onChange={(k) => (setOpenChests(0), setTab(k))} />
      {tab === 'world' ? (
        <>
          <WorldView
            map={VILLAGE}
            look={hub.avatar.data?.look}
            worn={hub.avatar.data?.worn}
            height={Math.round(height * 0.5)}
            chest={rewards.chests[0]?.key ?? null}
            hud={{ chests: rewards.chests.length, creatures: (rewards.creatures ?? []).filter((c) => c.count > 0).length }}
            onEnter={(place) => {
              if (place !== 'chest') return onPlace(place);
              setTab('chests');
              setOpenChests((n) => n + 1);
            }}
          />
          <AvatarCard onOpen={onAvatar} />
        </>
      ) : (
        <RewardsScreen tab={tab} openAll={openChests} />
      )}
    </View>
  );
}
