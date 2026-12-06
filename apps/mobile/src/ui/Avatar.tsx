import { useEffect, useState } from 'react';
import { Image, View } from 'react-native';

import { api } from '../api/client';
import { avatarLetters, pictureMime } from '../region';
import { Text, colors, styles } from './kit';

/** Pictures already loaded, by person and picture number, so that a list does not ask again. */
const loaded = new Map<string, string>();

export interface Person {
  id: number;
  /** The handle. */
  name?: string | null;
  first_name?: string | null;
  picture?: number | null;
}

/** A round picture of someone, or the first two letters of their first name without one. */
export function Avatar({ person, size = 32, label }: { person: Person; size?: number; label?: string }) {
  const key = person.picture ? `${person.id}:${person.picture}` : null;
  const [data, setData] = useState<string | null>(key ? (loaded.get(key) ?? null) : null);

  useEffect(() => {
    if (!key) return setData(null);
    const known = loaded.get(key);
    if (known) return setData(known);
    let current = true;
    api.memberPicture(person.id).then(
      (p) => {
        loaded.set(key, p.data);
        if (current) setData(p.data);
      },
      () => current && setData(null),
    );
    return () => {
      current = false;
    };
  }, [key, person.id]);

  const letters = avatarLetters(person.first_name, person.name);
  return (
    <View
      accessibilityLabel={label ?? person.first_name ?? person.name ?? undefined}
      style={{
        width: size,
        height: size,
        borderRadius: size / 2,
        overflow: 'hidden',
        backgroundColor: colors['home-wash'],
        alignItems: 'center',
        justifyContent: 'center',
      }}
    >
      {data ? (
        <Image source={{ uri: `data:${pictureMime(data)};base64,${data}` }} style={{ width: size, height: size }} />
      ) : (
        <Text style={[styles.label, { color: colors.home, fontSize: Math.round(size * 0.4), lineHeight: Math.round(size * 0.5) }]}>{letters}</Text>
      )}
    </View>
  );
}

/** Avatars side by side, overlapping, with a "+N" circle for the people that do not fit. */
export function AvatarStack({ people, extra, size = 32 }: { people: Person[]; extra: number; size?: number }) {
  const ring = { borderWidth: 2, borderColor: colors.surface, borderRadius: size / 2 + 2 };
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center' }}>
      {people.map((p, i) => (
        <View key={p.id} style={[ring, { marginLeft: i === 0 ? 0 : -Math.round(size / 4) }]}>
          <Avatar person={p} size={size} />
        </View>
      ))}
      {extra > 0 ? (
        <View
          style={[
            ring,
            {
              marginLeft: people.length === 0 ? 0 : -Math.round(size / 4),
              width: size + 4,
              height: size + 4,
              backgroundColor: colors.sunken,
              alignItems: 'center',
              justifyContent: 'center',
            },
          ]}
        >
          <Text style={[styles.label, { fontSize: Math.round(size * 0.38) }]}>{`+${extra}`}</Text>
        </View>
      ) : null}
    </View>
  );
}
