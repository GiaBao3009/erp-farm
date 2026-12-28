import { FarmLogKind } from '~/shared/farm-work';

// young: cây con. fruiting: cây đã cho trái
export type TreeGroup = 'young' | 'fruiting';

export interface GuideStage {
  id: string;
  name: string;
  treeGroup: TreeGroup;
}

// Dùng chung cho mọi đồi ở giai đoạn đó
export interface GuideTask {
  id: string;
  stageId: string;
  name: string;
  kind: FarmLogKind;
  note: string;
}

export interface HillStage {
  hillId: string;
  hillName: string;
  // null là chưa chọn giai đoạn
  stageId: string | null;
  startedOn: string | null;
}

export interface TaskProgress {
  hillId: string;
  taskId: string;
  // Số lần có trong Nhật ký từ ngày vào giai đoạn
  doneCount: number;
  lastDoneOn: string | null;
  isAssigned: boolean;
}

export interface Guide {
  stages: GuideStage[];
  tasks: GuideTask[];
  // Chỉ các đồi đang canh tác
  hills: HillStage[];
  progress: TaskProgress[];
}

export interface HillStageInput {
  stageId: string;
  startedOn: string;
}

export interface GuideTaskInput {
  stageId: string;
  name: string;
  kind: FarmLogKind;
  note: string;
}
