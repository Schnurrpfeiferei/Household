// The creatures' 3D models (#306), made with Tripo (Smart Mesh P1.0) from the prompts in
// assets/creatures/prompts.json and shrunk for phones by `scripts/creatures.mjs`. Metro needs each
// file named, so a species gets a line here when its model lands. A species without one is drawn flat
// (`CreatureArt`) in the chest opening and as coloured shapes in the world.

type Module = number | string | { uri: string };

const files: Record<string, Module> = {
  // MODELS: the list below is kept by scripts/creatures.mjs.
  mossling: require('../../assets/creatures/export/mossling.glb'),
  puddlefin: require('../../assets/creatures/export/puddlefin.glb'),
  crumbbug: require('../../assets/creatures/export/crumbbug.glb'),
  dustbunny: require('../../assets/creatures/export/dustbunny.glb'),
  sprouty: require('../../assets/creatures/export/sprouty.glb'),
  pebblet: require('../../assets/creatures/export/pebblet.glb'),
  drizzlet: require('../../assets/creatures/export/drizzlet.glb'),
  wickling: require('../../assets/creatures/export/wickling.glb'),
  kettlefox: require('../../assets/creatures/export/kettlefox.glb'),
  ladlepup: require('../../assets/creatures/export/ladlepup.glb'),
  breadwing: require('../../assets/creatures/export/breadwing.glb'),
  thimbleowl: require('../../assets/creatures/export/thimbleowl.glb'),
  pantrycat: require('../../assets/creatures/export/pantrycat.glb'),
  saltwhale: require('../../assets/creatures/export/saltwhale.glb'),
  hearthdrake: require('../../assets/creatures/export/hearthdrake.glb'),
  cinderkit: require('../../assets/creatures/export/cinderkit.glb'),
  tidelantern: require('../../assets/creatures/export/tidelantern.glb'),
  gildedstag: require('../../assets/creatures/export/gildedstag.glb'),
  ember_wyrm: require('../../assets/creatures/export/ember_wyrm.glb'),
  aurora_stag: require('../../assets/creatures/export/aurora_stag.glb'),
  hearthkeeper: require('../../assets/creatures/export/hearthkeeper.glb'),
  // END MODELS
};

/** Whether `species` has a 3D model. */
export const hasCreatureModel = (species: string): boolean => species in files;

/** The URL of the model of `species`, or null for a species without one. */
export function creatureModelUrl(species: string): string | null {
  const found = files[species];
  if (found === undefined) return null;
  return typeof found === 'string'
    ? found
    : typeof found === 'number'
      ? String(found)
      : found.uri;
}

/** The species that have a model. */
export const modelledSpecies = (): string[] => Object.keys(files);
