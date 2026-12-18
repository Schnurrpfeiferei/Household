// A house's room on a phone (#257): a flat plan seen from above, with each piece as a coloured block, until native
// 3D is measured on a device. Tapping a tile decorates as on the web.
import { useEffect } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, View, useWindowDimensions } from 'react-native';

import { footprint } from '../features/house';
import { Text } from '../ui/kit';
import { FLOOR_COLOURS, WALLPAPER_COLOURS, type HouseSceneProps } from './HouseScene';

export function HouseView({ room, layout, catalog, grid, selected = -1, onTile, onReady }: HouseSceneProps) {
  const { t } = useTranslation();
  // The flat plan has nothing to load.
  useEffect(() => onReady?.(), []); // eslint-disable-line react-hooks/exhaustive-deps
  const { width } = useWindowDimensions();
  const cell = Math.floor((Math.min(width, 480) - 48) / room);
  const size = cell * room;
  return (
    <View style={{ flex: 1, alignItems: 'center', justifyContent: 'center' }}>
      <View style={{ padding: 8, backgroundColor: WALLPAPER_COLOURS[layout.wallpaper] ?? '#f3e9d2', borderRadius: 12 }}>
        <View style={{ width: size, height: size, backgroundColor: FLOOR_COLOURS[layout.floor] ?? '#c8965f' }}>
          {Array.from({ length: room * room }, (_, i) => {
            const x = i % room;
            const z = Math.floor(i / room);
            return (
              <Pressable
                key={i}
                accessibilityRole="button"
                accessibilityLabel={t('house-tile', { x: x + 1, z: z + 1 })}
                onPress={() => onTile?.(x, z)}
                style={{ position: 'absolute', left: x * cell, top: z * cell, width: cell, height: cell, borderWidth: grid ? 0.5 : 0, borderColor: 'rgba(255,255,255,0.5)' }}
              />
            );
          })}
          {layout.pieces.map((p, i) => {
            const tiles = footprint(catalog, room, p);
            if (!tiles) return null;
            const xs = tiles.map(([x]) => x);
            const zs = tiles.map(([, z]) => z);
            const rug = catalog.find((c) => c.key === p.piece)?.rug;
            return (
              <View
                key={i}
                pointerEvents="none"
                style={{
                  position: 'absolute',
                  left: Math.min(...xs) * cell + 2,
                  top: Math.min(...zs) * cell + 2,
                  width: (Math.max(...xs) - Math.min(...xs) + 1) * cell - 4,
                  height: (Math.max(...zs) - Math.min(...zs) + 1) * cell - 4,
                  borderRadius: rug ? cell : 6,
                  backgroundColor: rug ? 'rgba(232,154,168,0.6)' : 'rgba(255,250,240,0.92)',
                  borderWidth: i === selected ? 3 : 1,
                  borderColor: i === selected ? '#ffcf4a' : 'rgba(0,0,0,0.2)',
                  alignItems: 'center',
                  justifyContent: 'center',
                }}
              >
                {rug ? null : (
                  <Text numberOfLines={2} style={{ fontSize: 10, textAlign: 'center', color: '#1d2433' }}>
                    {t(`house-piece-${p.piece}`)}
                  </Text>
                )}
              </View>
            );
          })}
        </View>
      </View>
    </View>
  );
}
