// The World (#182, #187, #253): a full-screen place to play, reached from the avatar menu. No header, no tab bar and
// no shortcuts to the household's features: the app works without ever opening it.
import { useEffect } from 'react';

import { useHub } from '../data/hub';
import { ISLAND } from '../world/map';
import { WorldView } from '../world/WorldView';

export function WorldScreen({ onChest, onClose, onDungeon }: { onChest: () => void; onClose: () => void; onDungeon?: (key: string) => void }) {
  const hub = useHub();
  const { rewards } = hub;

  // The village shows waiting chests and collected creatures, so they load here too.
  useEffect(() => {
    void rewards.load().then(() => hub.changed());
    void rewards.loadCreatures().then(() => hub.changed());
    void hub.avatar.load().then(() => hub.changed());
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  return (
    <WorldView
      map={ISLAND}
      look={hub.avatar.data?.look}
      worn={hub.avatar.data?.worn}
      chest={rewards.chests[0]?.key ?? null}
      onClose={onClose}
      onEnter={(place) => {
        if (place.key === 'chest') onChest();
        // The dungeons and their battles belong to their own screens; until they are wired, the gate stays shut.
        else if (place.key === 'dungeon') onDungeon?.(place.dungeon);
      }}
    />
  );
}
