// The World (#182, #187, #253, #256, #314): a full-screen place to play, reached from the avatar menu. No header, no tab
// bar and no shortcuts to the household's features: the app works without ever opening it. What is gathered goes
// into the pocket on the server.
import { useEffect, useMemo, useState } from 'react';

import { useHub } from '../data/hub';
import { creatureLook, hsl } from '../features/quests';
import { digSpots, propSpots } from '../world/gather';
import { ISLAND } from '../world/map';
import { island } from '../world/scatter';
import { WorldView } from '../world/WorldView';

/** Today in UTC, the server's day for gathering, until the server has said. */
const utcDay = () => new Date().toISOString().slice(0, 10);

export function WorldScreen({
  onChest,
  onClose,
  onDungeon,
  onHouse,
  neighbours = [],
}: {
  onChest: () => void;
  onClose: () => void;
  onDungeon?: (key: string) => void;
  /** Goes into a house: the person's own, or a household member's. */
  onHouse?: (owner?: { id: number; name: string }) => void;
  neighbours?: { id: number; name: string }[];
}) {
  const hub = useHub();
  const { rewards, pocket } = hub;
  // The island waits for the town, so its decorations load behind the loading screen too.
  const [townTried, setTownTried] = useState(hub.town.data !== null);

  // The village shows waiting chests and collected creatures, so they load here too.
  useEffect(() => {
    void rewards.load().then(() => hub.changed());
    void rewards.loadCreatures().then(() => hub.changed());
    void hub.avatar.load().then(() => hub.changed());
    void pocket.load().then(() => hub.changed());
    void hub.town.load().then(
      () => hub.changed(),
      () => undefined,
    ).finally(() => setTownTried(true));
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  const day = pocket.data?.day ?? utcDay();
  const spots = useMemo(() => [...propSpots(ISLAND, island(ISLAND).props), ...digSpots(ISLAND, day)], [day]);
  const gathered = pocket.data?.gathered;
  const picked = useMemo(() => new Set(gathered ?? []), [gathered]);
  const companion = rewards.companion();

  return (
    <WorldView
      map={ISLAND}
      look={hub.avatar.data?.look}
      worn={hub.avatar.data?.worn}
      chest={rewards.chests[0]?.key ?? null}
      companion={companion?.species ?? null}
      creature={companion ? hsl(creatureLook(companion.species, companion.rarity).hue, 60, 62) : undefined}
      spots={spots}
      picked={picked}
      pocket={pocket.data?.items ?? []}
      onGather={async (spot, item) => {
        try {
          const added = await pocket.gather(spot, item);
          hub.changed();
          return added;
        } catch {
          return null;
        }
      }}
      neighbours={neighbours}
      town={hub.town.data}
      townLoading={!townTried}
      onSaveTown={async (layout) => {
        try {
          await hub.town.save(layout);
          hub.changed();
          return true;
        } catch {
          return false;
        }
      }}
      onClose={onClose}
      onEnter={(place) => {
        if (place.key === 'chest') onChest();
        // A gate opens the dungeon's own screen (#254).
        else if (place.key === 'dungeon') onDungeon?.(place.dungeon);
        else if (place.key === 'home') onHouse?.();
        else if (place.key === 'visit' && neighbours[place.plot - 1]) onHouse?.(neighbours[place.plot - 1]);
      }}
    />
  );
}
