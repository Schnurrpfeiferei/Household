// The battle arena on the web: a live 3D scene (BattleScene), loaded with three.js only when a battle opens.
// Until it is ready, and if WebGL fails, the screen draws the creatures flat, so a battle always plays.

import { Component, lazy, Suspense, useCallback, useEffect, type ReactNode } from 'react';

import type { BattleStageProps } from './stage.types';

const Scene = lazy(() => import('./BattleScene').then((m) => ({ default: m.BattleScene })));

export function BattleStage(props: BattleStageProps) {
  const { onFlat } = props;
  useEffect(() => onFlat(true), [onFlat]);
  const onReady = useCallback(() => onFlat(false), [onFlat]);
  const onError = useCallback(() => onFlat(true), [onFlat]);
  return (
    <Fails onError={onError}>
      <Suspense fallback={null}>
        <Scene {...props} onReady={onReady} />
      </Suspense>
    </Fails>
  );
}

/** Catches a canvas that cannot start (no WebGL), so the flat arena stays. */
class Fails extends Component<{ onError: () => void; children: ReactNode }, { failed: boolean }> {
  state = { failed: false };
  static getDerivedStateFromError() {
    return { failed: true };
  }
  componentDidCatch() {
    this.props.onError();
  }
  render() {
    return this.state.failed ? null : this.props.children;
  }
}
