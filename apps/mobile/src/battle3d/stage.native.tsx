// A phone draws the battle from pictures until native 3D is measured on a device (#160): the screen shows the
// creatures itself.
import { useEffect } from 'react';

import type { BattleStageProps } from './stage.types';

export function BattleStage({ onFlat }: BattleStageProps) {
  useEffect(() => onFlat(true), [onFlat]);
  return null;
}
