export interface Plot {
  id: string;
  hillId: string;
  name: string;
  // Số ha dạng chuỗi, null khi chưa đo
  areaHa: string | null;
  treeCount: number | null;
  plantingYear: number | null;
  isActive: boolean;
}

export interface Hill {
  id: string;
  name: string;
  areaHa: string | null;
  plots: Plot[];
}

export type PlotInput = Omit<Plot, 'id'>;

export type HillInput = Pick<Hill, 'name' | 'areaHa'>;
