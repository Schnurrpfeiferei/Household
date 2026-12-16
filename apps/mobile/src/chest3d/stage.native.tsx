// A phone draws the opening from pictures until native 3D is measured on a device (#160).
import type { ChestStageProps } from './stage.types';
import { FlatChestStage } from './FlatStage';

export function ChestStage(props: ChestStageProps) {
  return <FlatChestStage {...props} />;
}
