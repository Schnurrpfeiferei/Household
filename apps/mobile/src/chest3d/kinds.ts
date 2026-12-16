// Which 3D model draws a chest kind, the same as the pictures of
// scripts/render-chest-sprites.mjs: the creature chest comes in wood, silver and
// gold by the colour of its rail (the material named `Teal`).

export type ChestFile = 'chest_creature' | 'chest_cloth' | 'chest_utility';

export const CHEST_KINDS: Record<string, { file: ChestFile; rail?: string }> = {
  wooden: { file: 'chest_creature' },
  silver: { file: 'chest_creature', rail: '#b9c2cc' },
  golden: { file: 'chest_creature', rail: '#f2c14e' },
  clothing: { file: 'chest_cloth' },
  boost: { file: 'chest_utility' },
  // The weekly chest (#251): the creature chest with a royal purple rail.
  royal: { file: 'chest_creature', rail: '#8e5bd9' },
};

/** The model of a chest kind; a kind the app does not know is a wooden creature chest. */
export const chestKind = (kind: string) => CHEST_KINDS[kind] ?? CHEST_KINDS.wooden;

/** The material whose colour a rail replaces. */
export const RAIL_MATERIAL = 'Teal';
