// The icon and name of a creature's element. The element is never shown by
// colour alone: the shape of the icon and the name say it too. An element the
// app does not know shows a plain question-mark icon and a general name.

import { useTranslation } from 'react-i18next';
import { View } from 'react-native';
import Svg, { Path } from 'react-native-svg';

import { elementTextKey, isElement } from '../features/quests';
import { Text, space } from './kit';

const PATHS = {
  fire: 'M12 3c1 3.5 5 5.5 5 10a5 5 0 0 1-10 0c0-2 1-3.2 2-4 .3 1.4 1 2 2 2 0-3-.5-5 1-8Z',
  water: 'M12 3.5c3 4 6 6.8 6 10.5a6 6 0 0 1-12 0c0-3.7 3-6.5 6-10.5Z',
  plant: 'M5 19c0-8 5-13 14-14 0 9-5 14-13 14ZM5 19l8-8',
  unknown: 'M4 12a8 8 0 1 0 16 0a8 8 0 1 0-16 0ZM9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.7.4-1 .9-1 1.7M12 17h.01',
} as const;

/** Colours that read on the light and the dark scheme. */
export const ELEMENT_COLOR = { fire: '#d9480f', water: '#1971c2', plant: '#2f8f3a', unknown: '#6b7280' } as const;

export function ElementIcon({ element, size = 18 }: { element: string; size?: number }) {
  const key = isElement(element) ? element : 'unknown';
  return (
    <View accessibilityElementsHidden importantForAccessibility="no-hide-descendants" aria-hidden>
      <Svg width={size} height={size} viewBox="0 0 24 24" fill="none">
        <Path d={PATHS[key]} stroke={ELEMENT_COLOR[key]} strokeWidth={1.8} strokeLinecap="round" strokeLinejoin="round" fill={key === 'plant' || key === 'unknown' ? 'none' : `${ELEMENT_COLOR[key]}33`} />
      </Svg>
    </View>
  );
}

/** The icon with the name beside it. */
export function ElementBadge({ element, size = 18 }: { element: string; size?: number }) {
  const { t } = useTranslation();
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s1 }}>
      <ElementIcon element={element} size={size} />
      <Text style={{ fontSize: 13, fontWeight: '600' }}>{t(elementTextKey(element))}</Text>
    </View>
  );
}
