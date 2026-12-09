// Preview of the creature chest and its clips (web only). Open the web app with ?chest.
// Developer tool, not part of the product: no translations.

import { Canvas, useFrame, useThree } from '@react-three/fiber';
import { useCallback, useEffect, useRef, useState } from 'react';
import { Pressable, Text, View } from 'react-native';
import { AnimationAction, AnimationMixer, LoopOnce, LoopRepeat, type Object3D } from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';

const FILES = {
  creature: require('../../assets/chest/export/chest_creature.glb'),
  cloth: require('../../assets/chest/export/chest_cloth.glb'),
  utility: require('../../assets/chest/export/chest_utility.glb'),
};
type Kind = keyof typeof FILES;
const KINDS: Kind[] = ['creature', 'cloth', 'utility'];
const urlOf = (kind: Kind): string => (typeof FILES[kind] === 'string' ? FILES[kind] : FILES[kind].uri);

type Clip = 'Idle' | 'Open' | 'OpenIdle';
export type Player = { play: (clip: Clip) => void; flow: () => void };

function Chest({ kind, onPlayer, onClip }: { kind: Kind; onPlayer: (p: Player) => void; onClip: (label: string) => void }) {
  const [root, setRoot] = useState<Object3D | null>(null);
  const mixer = useRef<AnimationMixer | null>(null);
  const actions = useRef<Partial<Record<Clip, AnimationAction>>>({});
  const current = useRef<AnimationAction | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);

  const play = useCallback((clip: Clip, fade = 0.25) => {
    const next = actions.current[clip];
    if (!next) return;
    next.reset();
    next.enabled = true;
    if (current.current && current.current !== next) next.crossFadeFrom(current.current, fade, false);
    next.play();
    current.current = next;
    onClip(clip);
  }, [onClip]);

  useEffect(() => {
    let gone = false;
    new GLTFLoader().loadAsync(urlOf(kind)).then((gltf) => {
      if (gone) return;
      gltf.scene.traverse((o) => {
        o.frustumCulled = false;
      });
      const m = new AnimationMixer(gltf.scene);
      mixer.current = m;
      for (const a of gltf.animations) {
        const action = m.clipAction(a);
        if (a.name === 'Open') {
          action.setLoop(LoopOnce, 1);
          action.clampWhenFinished = true;
        } else action.setLoop(LoopRepeat, Infinity);
        actions.current[a.name as Clip] = action;
      }
      // The real flow: Open ends, OpenIdle takes over and loops until the person closes it.
      m.addEventListener('finished', (e) => {
        if (e.action === actions.current.Open) play('OpenIdle', 0.3);
      });
      setRoot(gltf.scene);
      play('Idle');
    });
    return () => {
      gone = true;
      if (timer.current) clearTimeout(timer.current);
    };
  }, [play, kind]);

  useEffect(() => {
    onPlayer({
      play: (clip) => {
        if (timer.current) clearTimeout(timer.current);
        play(clip);
      },
      flow: () => {
        if (timer.current) clearTimeout(timer.current);
        play('Idle');
        timer.current = setTimeout(() => play('Open'), 1500);
      },
    });
  }, [onPlayer, play]);

  useFrame((_, delta) => mixer.current?.update(delta));
  return root ? <primitive object={root} /> : null;
}

function Orbit() {
  const camera = useThree((s) => s.camera);
  const element = useThree((s) => s.gl.domElement);
  useEffect(() => {
    const controls = new OrbitControls(camera, element);
    controls.target.set(0, 0.6, 0);
    controls.enablePan = false;
    controls.minDistance = 1.5;
    controls.maxDistance = 8;
    controls.update();
    return () => controls.dispose();
  }, [camera, element]);
  return null;
}

export function ChestPreview() {
  const player = useRef<Player | null>(null);
  const [label, setLabel] = useState('loading');
  const [kind, setKind] = useState<Kind>('creature');
  const onPlayer = useCallback((p: Player) => {
    player.current = p;
  }, []);
  const button = (text: string, onPress: () => void, active?: boolean) => (
    <Pressable
      key={text}
      onPress={onPress}
      style={{ paddingVertical: 10, paddingHorizontal: 16, borderRadius: 12, backgroundColor: active ? '#2f7f78' : '#e4e7ea', margin: 4 }}
    >
      <Text style={{ color: active ? '#fff' : '#222', fontWeight: '600' }}>{text}</Text>
    </Pressable>
  );
  return (
    <View style={{ flex: 1, backgroundColor: '#f2f3f5', height: '100vh' as unknown as number }}>
      <View style={{ flex: 1 }}>
        <Canvas flat camera={{ position: [0, 1.2, 3.4], fov: 35 }}>
          <ambientLight intensity={1.8} />
          <directionalLight position={[2, 3, 4]} intensity={1.4} />
          <directionalLight position={[-3, 2, -3]} intensity={0.6} />
          <Chest key={kind} kind={kind} onPlayer={onPlayer} onClip={setLabel} />
          <Orbit />
        </Canvas>
      </View>
      <View style={{ flexDirection: 'row', justifyContent: 'center', paddingTop: 8 }}>
        {KINDS.map((k) => button(k, () => setKind(k), kind === k))}
      </View>
      <Text style={{ textAlign: 'center', padding: 6, color: '#555' }}>playing: {label} (drag to turn, scroll to zoom)</Text>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', justifyContent: 'center', padding: 12 }}>
        {button('Idle (loop)', () => player.current?.play('Idle'), label === 'Idle')}
        {button('Open (once)', () => player.current?.play('Open'), label === 'Open')}
        {button('OpenIdle (loop)', () => player.current?.play('OpenIdle'), label === 'OpenIdle')}
        {button('Idle → Open → OpenIdle', () => player.current?.flow())}
      </View>
    </View>
  );
}
