// The world's Tripo models (docs/design/3D-ASSETS.md) by key, kept apart from the loader so that a screen can ask
// whether a model exists without bundling three.js. scripts/world-models.mjs writes the list below; do not edit it
// by hand.

export type Source = number | string | { uri: string };

export const MODELS: Record<string, Source> = {
  // MODELS:
  pine: require('../../assets/world/export/pine.glb'),
  oak: require('../../assets/world/export/oak.glb'),
  palm: require('../../assets/world/export/palm.glb'),
  rock: require('../../assets/world/export/rock.glb'),
  boulder: require('../../assets/world/export/boulder.glb'),
  bush: require('../../assets/world/export/bush.glb'),
  flower: require('../../assets/world/export/flower.glb'),
  mushroom: require('../../assets/world/export/mushroom.glb'),
  reed: require('../../assets/world/export/reed.glb'),
  shell: require('../../assets/world/export/shell.glb'),
  conch: require('../../assets/world/export/conch.glb'),
  sand_dollar: require('../../assets/world/export/sand_dollar.glb'),
  coral: require('../../assets/world/export/coral.glb'),
  plaza_fountain: require('../../assets/world/export/plaza_fountain.glb'),
  bridge: require('../../assets/world/export/bridge.glb'),
  pier: require('../../assets/world/export/pier.glb'),
  dig_spot: require('../../assets/world/export/dig_spot.glb'),
  house_cottage: require('../../assets/world/export/house_cottage.glb'),
  house_cabin: require('../../assets/world/export/house_cabin.glb'),
  mossy_burrow: require('../../assets/world/export/mossy_burrow.glb'),
  tide_cave: require('../../assets/world/export/tide_cave.glb'),
  ember_hollow: require('../../assets/world/export/ember_hollow.glb'),
  sky_spire: require('../../assets/world/export/sky_spire.glb'),
  night_garden: require('../../assets/world/export/night_garden.glb'),
  bed_single: require('../../assets/world/export/bed_single.glb'),
  bed_double: require('../../assets/world/export/bed_double.glb'),
  table_round: require('../../assets/world/export/table_round.glb'),
  table_long: require('../../assets/world/export/table_long.glb'),
  chair: require('../../assets/world/export/chair.glb'),
  stool: require('../../assets/world/export/stool.glb'),
  armchair: require('../../assets/world/export/armchair.glb'),
  sofa: require('../../assets/world/export/sofa.glb'),
  bookshelf: require('../../assets/world/export/bookshelf.glb'),
  dresser: require('../../assets/world/export/dresser.glb'),
  workbench: require('../../assets/world/export/workbench.glb'),
  lamp_floor: require('../../assets/world/export/lamp_floor.glb'),
  plant_pot: require('../../assets/world/export/plant_pot.glb'),
  flower_vase: require('../../assets/world/export/flower_vase.glb'),
  fruit_bowl: require('../../assets/world/export/fruit_bowl.glb'),
  shell_lamp: require('../../assets/world/export/shell_lamp.glb'),
  fish_tank: require('../../assets/world/export/fish_tank.glb'),
  fossil_display: require('../../assets/world/export/fossil_display.glb'),
  fireplace: require('../../assets/world/export/fireplace.glb'),
  stove: require('../../assets/world/export/stove.glb'),
  glowcap_lamp: require('../../assets/world/export/glowcap_lamp.glb'),
  moon_lamp: require('../../assets/world/export/moon_lamp.glb'),
  rug_round: require('../../assets/world/export/rug_round.glb'),
  rug_long: require('../../assets/world/export/rug_long.glb'),
  berry_snack: require('../../assets/world/export/berry_snack.glb'),
  hearty_stew: require('../../assets/world/export/hearty_stew.glb'),
  xp_potion: require('../../assets/world/export/xp_potion.glb'),
  great_xp_potion: require('../../assets/world/export/great_xp_potion.glb'),
  grand_xp_elixir: require('../../assets/world/export/grand_xp_elixir.glb'),
  health_tonic: require('../../assets/world/export/health_tonic.glb'),
  attack_tonic: require('../../assets/world/export/attack_tonic.glb'),
  defense_tonic: require('../../assets/world/export/defense_tonic.glb'),
  speed_tonic: require('../../assets/world/export/speed_tonic.glb'),
  // END MODELS
};

export const uri = (m: Source) => (typeof m === 'string' ? m : typeof m === 'number' ? String(m) : m.uri);

/** Whether the world has a model for `key`. */
export const hasWorldModel = (key: string): boolean => key in MODELS;

