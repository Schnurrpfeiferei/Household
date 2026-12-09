// Preview of the world models (web only). Open the web app with ?world.
// Developer tool, not part of the product: no translations.

import { Canvas, useThree } from '@react-three/fiber';
import { useEffect, useState } from 'react';
import { Pressable, Text, View } from 'react-native';
import { Box3, Vector3, type Object3D } from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';

const FILES = {
  farm_house: require('../../assets/world/export/farm_house.glb'),
  house: require('../../assets/world/export/house.glb'),
  wooden_fence: require('../../assets/world/export/wooden_fence.glb'),
};
type Kind = keyof typeof FILES;
const KINDS: Kind[] = ['farm_house', 'house', 'wooden_fence'];
const urlOf = (kind: Kind): string => (typeof FILES[kind] === 'string' ? FILES[kind] : FILES[kind].uri);

function Model({ kind, onSize }: { kind: Kind; onSize: (size: Vector3) => void }) {
  const [root, setRoot] = useState<Object3D | null>(null);
  useEffect(() => {
    let gone = false;
    new GLTFLoader().loadAsync(urlOf(kind)).then((gltf) => {
      if (gone) return;
      onSize(new Box3().setFromObject(gltf.scene).getSize(new Vector3()));
      setRoot(gltf.scene);
    });
    return () => {
      gone = true;
    };
  }, [kind, onSize]);
  return root ? <primitive object={root} /> : null;
}

function Orbit() {
  const camera = useThree((s) => s.camera);
  const element = useThree((s) => s.gl.domElement);
  useEffect(() => {
    const controls = new OrbitControls(camera, element);
    controls.target.set(0, 0.4, 0);
    controls.enablePan = false;
    controls.minDistance = 0.8;
    controls.maxDistance = 6;
    controls.update();
    return () => controls.dispose();
  }, [camera, element]);
  return null;
}

export function WorldPreview() {
  const [kind, setKind] = useState<Kind>('farm_house');
  const [size, setSize] = useState('loading');
  const onSize = (s: Vector3) => setSize(`${s.x.toFixed(2)} x ${s.y.toFixed(2)} x ${s.z.toFixed(2)} m`);
  return (
    <View style={{ flex: 1, backgroundColor: '#f2f3f5', height: '100vh' as unknown as number }}>
      <View style={{ flex: 1 }}>
        <Canvas flat camera={{ position: [1.4, 1.1, 2], fov: 35 }}>
          <ambientLight intensity={1.8} />
          <directionalLight position={[2, 3, 4]} intensity={1.4} />
          <directionalLight position={[-3, 2, -3]} intensity={0.6} />
          <Model key={kind} kind={kind} onSize={onSize} />
          <Orbit />
        </Canvas>
      </View>
      <View style={{ flexDirection: 'row', justifyContent: 'center', paddingTop: 8 }}>
        {KINDS.map((k) => (
          <Pressable
            key={k}
            onPress={() => setKind(k)}
            style={{ paddingVertical: 10, paddingHorizontal: 16, borderRadius: 12, backgroundColor: kind === k ? '#2f7f78' : '#e4e7ea', margin: 4 }}
          >
            <Text style={{ color: kind === k ? '#fff' : '#222', fontWeight: '600' }}>{k}</Text>
          </Pressable>
        ))}
      </View>
      <Text style={{ textAlign: 'center', padding: 10, color: '#555' }}>{size} (drag to turn, scroll to zoom)</Text>
    </View>
  );
}
