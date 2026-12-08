// One thing to wear: its picture, framed when worn, dimmed with a lock when it
// is still to be found.

import { type ReactNode } from 'react';
import { View } from 'react-native';
import Svg, { Path, Rect } from 'react-native-svg';

import { colors, Pressable, radius, space, Text, styles } from '../ui/kit';

const SIZE = 74;

function Lock() {
  return (
    <View style={{ position: 'absolute', right: 4, bottom: 4, borderRadius: radius.pill, padding: 3, backgroundColor: colors.inverse }}>
      <Svg width={14} height={14} viewBox="0 0 24 24" fill="none">
        <Rect x={5} y={10} width={14} height={11} rx={2.5} fill={colors['on-inverse']} />
        <Path d="M8 10 V7.5 a4 4 0 0 1 8 0 V10" stroke={colors['on-inverse']} strokeWidth={2.4} />
      </Svg>
    </View>
  );
}

export function ItemTile({
  children,
  label,
  caption,
  selected,
  locked,
  onPress,
}: {
  /** The picture of the item. */
  children?: ReactNode;
  /** What a screen reader says. */
  label: string;
  /** Shown in place of a picture, for wearing nothing. */
  caption?: string;
  selected: boolean;
  locked?: boolean;
  onPress: () => void;
}) {
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={label}
      accessibilityState={{ selected, disabled: !!locked }}
      disabled={locked}
      onPress={onPress}
      style={{
        width: SIZE,
        height: SIZE,
        alignItems: 'center',
        justifyContent: 'center',
        borderRadius: radius.medium,
        borderWidth: 2.5,
        borderColor: selected ? colors.ink : 'transparent',
        backgroundColor: colors.sunken,
        padding: space.s1,
      }}
    >
      {children ? <View style={{ opacity: locked ? 0.35 : 1 }}>{children}</View> : null}
      {caption ? <Text style={styles.meta}>{caption}</Text> : null}
      {locked ? <Lock /> : null}
    </Pressable>
  );
}
