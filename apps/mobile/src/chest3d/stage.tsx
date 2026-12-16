// The opening of a chest on the web: the live 3D scene (ChestScene), loaded with
// three.js only when a chest opens. Until it is ready, and if WebGL fails, the
// flat stage stands in, so a chest always opens.

import { Component, lazy, Suspense, useCallback, useState, type ReactNode } from 'react';

import { FlatChestStage } from './FlatStage';
import type { ChestStageProps } from './stage.types';

const Scene = lazy(() => import('./ChestScene').then((m) => ({ default: m.ChestScene })));

export function ChestStage(props: ChestStageProps) {
  const [state, setState] = useState<'loading' | 'ready' | 'broken'>('loading');
  const { onFlat } = props;
  const onReady = useCallback(() => {
    setState('ready');
    onFlat?.(false);
  }, [onFlat]);
  const onError = useCallback(() => {
    setState('broken');
    onFlat?.(true);
  }, [onFlat]);
  return (
    <>
      {state !== 'ready' ? <FlatChestStage {...props} /> : null}
      {state !== 'broken' ? (
        <Fails onError={onError}>
          <Suspense fallback={null}>
            <Scene {...props} onReady={onReady} onError={onError} />
          </Suspense>
        </Fails>
      ) : null}
    </>
  );
}

/** Catches a canvas that cannot start (no WebGL), so the flat stage stays. */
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
