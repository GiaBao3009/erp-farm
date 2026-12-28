import { FarmLogKind } from '~/shared/farm-work';

import { IconName } from './icon';

// Mỗi loại việc một biểu tượng, màu nền là .tile--<loại việc> trong styles.scss
export const WORK_ICONS: Record<FarmLogKind, IconName> = {
  fertilizing: 'farm',
  spraying: 'spray',
  watering: 'water',
  pruning: 'cut',
  mowing: 'cut',
  flower_treatment: 'spray',
  other: 'labor',
};
