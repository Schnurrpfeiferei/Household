// The 3D stage: one figure on one skeleton, with an orbiting camera. Web only.

import { Canvas, useFrame, useThree } from '@react-three/fiber';
import { useEffect, useState } from 'react';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';

import { dress, loadFigure, type Figure, type Look } from './figure';
import { urlOf } from './models';

export type { Figure, Look };

type Props = { look: Look; onReady: (figure: Figure) => void; onError: () => void; /** "Reduce motion" is on: the figure stands still. */ still?: boolean };

function Model({ look, onReady, onError, still }: Props) {
  const [figure, setFigure] = useState<Figure | null>(null);

  useEffect(() => {
    let gone = false;
    loadFigure(urlOf).then(
      (loaded) => {
        if (gone) return;
        setFigure(loaded);
        onReady(loaded);
      },
      (error) => {
        console.error(error);
        if (!gone) onError();
      },
    );
    return () => {
      gone = true;
    };
  }, [onReady, onError]);

  useEffect(() => {
    if (figure) dress(figure, look);
  }, [figure, look]);

  useFrame((_, delta) => {
    if (!still) figure?.mixer.update(delta);
  });

  return figure ? <primitive object={figure.root} /> : null;
}

/** Drag to turn the camera around the figure, scroll or pinch to zoom. */
function Orbit() {
  const camera = useThree((s) => s.camera);
  const element = useThree((s) => s.gl.domElement);
  useEffect(() => {
    const controls = new OrbitControls(camera, element);
    controls.target.set(0, 0.85, 0);
    controls.enablePan = false;
    controls.minDistance = 1.2;
    controls.maxDistance = 7;
    controls.update();
    return () => controls.dispose();
  }, [camera, element]);
  return null;
}

export function AvatarScene(props: Props) {
  return (
    // `flat` turns tone mapping off, so the colours match the swatches.
    <Canvas flat camera={{ position: [0, 1.1, 3.6], fov: 35 }}>
      <ambientLight intensity={1.8} />
      <directionalLight position={[2, 3, 4]} intensity={1.4} />
      <directionalLight position={[-3, 2, -3]} intensity={0.6} />
      <Model {...props} />
      <Orbit />
    </Canvas>
  );
}
