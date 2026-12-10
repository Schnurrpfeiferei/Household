// The spaces a person can switch between and the people shown for each.

import { useTranslation } from 'react-i18next';

import type { Hub } from '../data/hub';
import { personal, sameSpace, type Space } from '../offline/collection';
import type { Person } from '../ui/Avatar';

export interface SpaceOption {
  space: Space;
  label: string;
}

/** The personal space and every household, and which one is current (personal if the chosen one is gone). */
export function useSpaces(hub: Hub, chosen: Space): { spaces: SpaceOption[]; current: Space; currentLabel: string; me: Person; peopleOf: (s: Space) => Person[] } {
  const { t } = useTranslation();
  const spaces: SpaceOption[] = [
    { space: personal, label: t('space-personal') },
    ...hub.households.map((h) => ({ space: { kind: 'household', id: h.id } as Space, label: h.name })),
  ];
  const current = spaces.some((s) => sameSpace(s.space, chosen)) ? chosen : personal;
  const currentLabel = spaces.find((s) => sameSpace(s.space, current))?.label ?? '';
  const me: Person = { id: hub.user.id, name: hub.profile.handle ?? hub.user.name, first_name: hub.profile.first_name, picture: hub.profile.picture };
  const peopleOf = (s: Space): Person[] => (s.kind === 'personal' ? [me] : (hub.households.find((h) => h.id === s.id)?.members ?? [me]));
  return { spaces, current, currentLabel, me, peopleOf };
}
