// The World (#182, #187): the village, reached from the avatar menu. The avatar, quests, items, creatures and
// chests are menu entries of their own. A fun extra next to the household's jobs, not one of them.
import { useEffect } from 'react';
import { View, useWindowDimensions } from 'react-native';

import { useHub } from '../data/hub';
import { space } from '../ui/kit';
import { VILLAGE, type Place } from '../world/map';
import { WorldView } from '../world/WorldView';

export function WorldScreen({ onPlace, onChest }: { onPlace: (place: Exclude<Place['key'], 'chest'>) => void; onChest: () => void }) {
  const hub = useHub();
  const { height } = useWindowDimensions();
  const { rewards } = hub;

  // The village shows waiting chests and collected creatures, so they load here too.
  useEffect(() => {
    void rewards.load().then(() => hub.changed());
    void rewards.loadCreatures().then(() => hub.changed());
    void hub.avatar.load().then(() => hub.changed());
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  return (
    <View style={{ gap: space.s4 }}>
      <WorldView
        map={VILLAGE}
        look={hub.avatar.data?.look}
        worn={hub.avatar.data?.worn}
        height={Math.round(height * 0.5)}
        chest={rewards.chests[0]?.key ?? null}
        hud={{ chests: rewards.chests.length, creatures: (rewards.creatures ?? []).filter((c) => c.count > 0).length }}
        onEnter={(place) => (place === 'chest' ? onChest() : onPlace(place))}
      />
    </View>
  );
}
