// The village character who hands out the day's quests (#230): it hops in, a
// speech bubble pops up and the story types itself out, then the quests come
// in one by one. A tap on the bubble shows the whole story at once. The
// character then stays above the quests, gently bobbing. Later visits of the
// day show it already told, and with "reduce motion" nothing moves at all.

import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { Animated, Easing, Pressable, View } from 'react-native';

import { AvatarPicture } from '../avatar3d/pictures';
import { HAPPY_FACE, typedLength, type QuestGiver as Giver } from '../features/questGiver';
import { Text, colors, radius, space, styles } from './kit';
import { ease, motion, useReducedMotion } from './motion';

const TYPE_MS = 28;
const FIGURE = 104;

export function QuestGiver({
  giver,
  nameKey,
  storyKey,
  quests,
  animate,
}: {
  giver: Giver;
  nameKey: string;
  storyKey: string;
  /** The rows of the day's quests, shown once the story is told. */
  quests: ReactNode[];
  /** The first visit of the day: hop in and tell the story. Otherwise it is already there. */
  animate: boolean;
}) {
  const { t } = useTranslation();
  const reducedMotion = useReducedMotion();
  const reduced = reducedMotion || !animate;
  const name = t(nameKey);
  const story = t(storyKey);

  const enter = useRef(new Animated.Value(reduced ? 1 : 0)).current;
  const bubble = useRef(new Animated.Value(reduced ? 1 : 0)).current;
  const bob = useRef(new Animated.Value(0)).current;
  const rows = useMemo(() => quests.map(() => new Animated.Value(reduced ? 1 : 0)), [quests.length]); // eslint-disable-line react-hooks/exhaustive-deps
  const [typed, setTyped] = useState(reduced ? story.length : 0);
  const told = typed >= story.length;

  // In: the character hops up, then the bubble pops out of it.
  useEffect(() => {
    if (reduced) {
      enter.setValue(1);
      bubble.setValue(1);
      setTyped(story.length);
      return;
    }
    Animated.sequence([
      Animated.spring(enter, { toValue: 1, useNativeDriver: true, damping: 11, stiffness: 160, mass: 0.8 }),
      Animated.spring(bubble, { toValue: 1, useNativeDriver: true, damping: 14, stiffness: 220 }),
    ]).start();
  }, [reduced]); // eslint-disable-line react-hooks/exhaustive-deps

  // The story types itself out once the bubble is there.
  useEffect(() => {
    if (reduced || told) return;
    const start = Date.now() + motion.sheet;
    const timer = setInterval(() => setTyped(typedLength(story, Date.now() - start, TYPE_MS)), TYPE_MS);
    return () => clearInterval(timer);
  }, [reduced, told, story]);

  // The character bobs while it talks, gives a happy hop when it is done, then idles.
  useEffect(() => {
    if (reducedMotion) return;
    if (!told) {
      const loop = Animated.loop(
        Animated.sequence([
          Animated.timing(bob, { toValue: 1, duration: 260, easing: Easing.inOut(Easing.sin), useNativeDriver: true }),
          Animated.timing(bob, { toValue: 0, duration: 260, easing: Easing.inOut(Easing.sin), useNativeDriver: true }),
        ]),
      );
      loop.start();
      return () => loop.stop();
    }
    const idle = Animated.sequence([
      ...(reduced
        ? []
        : [
            Animated.timing(bob, { toValue: 3, duration: 160, easing: ease, useNativeDriver: true }),
            Animated.spring(bob, { toValue: 0, useNativeDriver: true, damping: 8, stiffness: 200 }),
          ]),
      Animated.loop(
        Animated.sequence([
          Animated.timing(bob, { toValue: 0.6, duration: 1400, easing: Easing.inOut(Easing.sin), useNativeDriver: true }),
          Animated.timing(bob, { toValue: 0, duration: 1400, easing: Easing.inOut(Easing.sin), useNativeDriver: true }),
        ]),
      ),
    ]);
    idle.start();
    return () => idle.stop();
  }, [reducedMotion, reduced, told]); // eslint-disable-line react-hooks/exhaustive-deps

  // Then the quests come in one by one.
  useEffect(() => {
    if (!told || reduced) return;
    Animated.stagger(
      90,
      rows.map((v) => Animated.timing(v, { toValue: 1, duration: motion.sheet, easing: ease, useNativeDriver: true })),
    ).start();
  }, [told, reduced, rows]);

  const figureStyle = {
    opacity: enter,
    transform: [
      { translateY: Animated.add(enter.interpolate({ inputRange: [0, 1], outputRange: [40, 0] }), bob.interpolate({ inputRange: [0, 1], outputRange: [0, -4] })) },
      { scale: enter.interpolate({ inputRange: [0, 1], outputRange: [0.85, 1] }) },
    ],
  };
  const bubbleStyle = {
    opacity: bubble,
    transform: [
      { translateX: bubble.interpolate({ inputRange: [0, 1], outputRange: [-16, 0] }) },
      { scale: bubble.interpolate({ inputRange: [0, 1], outputRange: [0.6, 1] }) },
    ],
  };

  return (
    <View style={[styles.sheet, { gap: space.s4, backgroundColor: colors['world-wash'] }]}>
      <View style={{ flexDirection: 'row', alignItems: 'flex-end', gap: space.s3 }}>
        <Animated.View style={figureStyle}>
          <AvatarPicture look={giver.look} worn={giver.worn} face={told ? HAPPY_FACE : giver.face} size={FIGURE} label={t('quest-giver-a11y', { name })} />
        </Animated.View>
        <Animated.View style={[{ flex: 1, marginBottom: space.s6 }, bubbleStyle]}>
          <Pressable
            disabled={told}
            onPress={() => setTyped(story.length)}
            accessibilityRole={told ? 'text' : 'button'}
            accessibilityLabel={`${name}: ${story}`}
            accessibilityHint={told ? undefined : t('quest-giver-skip')}
            accessibilityLiveRegion="polite"
            style={{ backgroundColor: colors.surface, borderRadius: radius.medium, padding: space.s4, gap: space.s1, boxShadow: colors.shadow }}
          >
            <Text style={[styles.label, { color: colors.world }]}>{name}</Text>
            {/* The whole text keeps the bubble's size; the untyped part is invisible. */}
            <Text style={styles.subheading}>
              {story.slice(0, typed)}
              <Text style={{ opacity: 0 }}>{story.slice(typed)}</Text>
            </Text>
          </Pressable>
          {/* The tail, pointing at the character. */}
          <View
            pointerEvents="none"
            style={{ position: 'absolute', left: -7, bottom: space.s4, width: 16, height: 16, backgroundColor: colors.surface, transform: [{ rotate: '45deg' }] }}
          />
        </Animated.View>
      </View>
      {told ? (
        <View style={{ gap: space.s3 }}>
          <Text style={styles.label}>{t('quest-giver-handover', { count: quests.length })}</Text>
          {quests.map((row, i) => (
            <Animated.View
              key={i}
              style={{ opacity: rows[i], transform: [{ translateY: rows[i].interpolate({ inputRange: [0, 1], outputRange: [12, 0] }) }] }}
            >
              {row}
            </Animated.View>
          ))}
          <Text style={styles.note}>{t('quests-reset')}</Text>
        </View>
      ) : null}
    </View>
  );
}
