// Every item of the 3D avatar. The values are the ids in export/manifest.json, where
// each item's slot and file are named; items.test.ts keeps the two in step.

import manifest from '../../assets/avatar3d/export/manifest.json';

export enum AvatarItem {
  HairBraids = 'hair_braids',
  HairShort = 'hair_short',

  TopTank = 'top_tank',
  TopTankBlue = 'top_tank_blue',
  TopTankRed = 'top_tank_red',
  TopTankBlack = 'top_tank_black',
  TopBunnyTshirt = 'top_bunny_tshirt',
  TopBunnyTshirtMint = 'top_bunny_tshirt_mint',
  TopBunnyTshirtYellow = 'top_bunny_tshirt_yellow',
  TopBunnyTshirtStripes = 'top_bunny_tshirt_stripes',
  TopHoodie = 'top_hoodie',
  TopHoodieRed = 'top_hoodie_red',
  TopHoodieGreen = 'top_hoodie_green',
  TopHoodieStripes = 'top_hoodie_stripes',
  TopOpenHoodie = 'top_open_hoodie',
  TopOpenHoodieGrey = 'top_open_hoodie_grey',
  TopOpenHoodieOrange = 'top_open_hoodie_orange',
  TopOpenHoodieTeal = 'top_open_hoodie_teal',
  TopPlainTshirt = 'top_plain_tshirt',
  TopPlainTshirtNavy = 'top_plain_tshirt_navy',
  TopPlainTshirtYellow = 'top_plain_tshirt_yellow',
  TopPlainTshirtGreen = 'top_plain_tshirt_green',

  BottomBriefs = 'bottom_briefs',
  BottomBriefsPink = 'bottom_briefs_pink',
  BottomBriefsBlue = 'bottom_briefs_blue',
  BottomBriefsMint = 'bottom_briefs_mint',
  BottomJeans = 'bottom_jeans',
  BottomJeansBlack = 'bottom_jeans_black',
  BottomJeansLight = 'bottom_jeans_light',
  BottomJeansOlive = 'bottom_jeans_olive',

  ShoesBaby = 'shoes_baby',
  ShoesBabyBlue = 'shoes_baby_blue',
  ShoesBabyMint = 'shoes_baby_mint',
  ShoesBabyLilac = 'shoes_baby_lilac',
  ShoesSneakers = 'shoes_sneakers',
  ShoesSneakersRed = 'shoes_sneakers_red',
  ShoesSneakersNavy = 'shoes_sneakers_navy',
  ShoesSneakersBlack = 'shoes_sneakers_black',

  FaceFriendly = 'face_friendly',
  FaceLaughing = 'face_laughing',
  FaceCurious = 'face_curious',
  FaceSleepy = 'face_sleepy',
  FaceCheeky = 'face_cheeky',
  FaceDetermined = 'face_determined',
}

export type AvatarEntry = {
  slot: string;
  /** The model in assets/avatar3d/export. Every colour of a piece shares it. */
  file: string;
  /** The translation key of the piece's name. Faces have none: nobody picks them. */
  name?: string;
};

/** Slot, file and name of every item. */
export const AVATAR_ITEMS = Object.fromEntries(
  manifest.items.map((item) => [
    item.id,
    { slot: item.slot, file: item.file, name: item.slot === 'face' ? undefined : `avatar3d-${item.slot}-${item.variantOf ?? item.id}` },
  ]),
) as Record<AvatarItem, AvatarEntry>;
