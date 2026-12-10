// A walk and an idle for the avatar's skeleton (#159). The rig only has a wave, so these clips are made in code from
// the bone names of `body_base.glb`; they play on the figure's mixer like the wave does.
import { AnimationClip, PropertyBinding, Quaternion, QuaternionKeyframeTrack, Vector3 } from 'three';

/** The bone's turn at rest, so a clip turns from there; identity when unknown. */
export type Rest = (bone: string) => Quaternion | undefined;

/** The name three gives a glTF node (it drops dots: `thigh.L` is `thighL`). */
export const nodeName = (bone: string) => PropertyBinding.sanitizeNodeName(bone);

const X = new Vector3(1, 0, 0);
const Z = new Vector3(0, 0, 1);

/** Keyframes of a bone turning about `axis` by the given angles (radians), evenly over `seconds`, looping. */
export function swing(bone: string, axis: Vector3, angles: number[], seconds: number, rest: Rest = () => undefined): QuaternionKeyframeTrack {
  const times = angles.map((_, i) => (i * seconds) / (angles.length - 1));
  const base = rest(nodeName(bone)) ?? new Quaternion();
  const values = angles.flatMap((a) => base.clone().multiply(new Quaternion().setFromAxisAngle(axis, a)).toArray());
  return new QuaternionKeyframeTrack(`${nodeName(bone)}.quaternion`, times, values);
}

/** Legs and arms swing in opposite pairs. The scene bobs the whole figure twice a stride (a hips track would replace the rest pose). */
export function walkClip(rest?: Rest, seconds = 0.7, stride = 0.6): AnimationClip {
  const a = [stride, 0, -stride, 0, stride];
  const b = a.map((v) => -v);
  const arm = (s: number[]) => s.map((v) => v * 0.8);
  return new AnimationClip('walk', seconds, [
    swing('thigh.L', X, a, seconds, rest),
    swing('thigh.R', X, b, seconds, rest),
    swing('shin.L', X, [0, 0.5, 0, 0, 0].map((v) => v * stride * 1.4), seconds, rest),
    swing('shin.R', X, [0, 0, 0, 0.5, 0].map((v) => v * stride * 1.4), seconds, rest),
    swing('upper_arm.L', X, arm(b), seconds, rest),
    swing('upper_arm.R', X, arm(a), seconds, rest),
  ]);
}

/** A slow breath: the chest leans a little and the arms hang loose. */
export function idleClip(rest?: Rest, seconds = 3): AnimationClip {
  return new AnimationClip('idle', seconds, [swing('chest', X, [0, 0.04, 0], seconds, rest), swing('upper_arm.L', Z, [0.05, 0.1, 0.05], seconds, rest), swing('upper_arm.R', Z, [-0.05, -0.1, -0.05], seconds, rest)]);
}
