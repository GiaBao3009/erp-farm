import { FarmLogKind } from '~/shared/farm-work';
import { TreeAge } from '~/shared/tree-age';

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
  // true: app tự chọn giai đoạn theo tháng trồng. false: người dùng chọn
  isByAge: boolean;
  // null khi chưa đủ tháng và năm trồng
  age: TreeAge | null;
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

// todo: nên làm, giao được. assigned: đã giao, chưa xong. nothing: không cần làm.
// no_stage: đồi chưa chọn giai đoạn. unusable: AI không trả lời, hoặc app bỏ vì có tên thuốc, liều
// answered: hỏi chuyện đã làm, chỉ có câu trả lời
export type AdviceState = 'todo' | 'assigned' | 'nothing' | 'answered' | 'no_stage' | 'unusable';

export interface HillAdvice {
  hillId: string;
  hillName: string;
  stageName: string | null;
  plotId: string | null;
  state: AdviceState;
  taskName: string;
  taskKind: FarmLogKind | null;
  why: string;
  startDate: string | null;
  endDate: string | null;
  // guide: máy chủ đã đối chiếu, việc có thật trong Cẩm nang. ai: chưa kiểm chứng
  source: 'guide' | 'ai' | null;
}

// Câu trả lời của AI cho cả vườn
export interface Advice {
  question: string;
  intro: string;
  askedOn: string;
  // null là chưa có nhật ký, không có dự báo
  logUntil: string | null;
  // Người hỏi chưa được xem Nhật ký nên AI không đọc nhật ký
  isLogHidden: boolean;
  forecastUntil: string | null;
  hills: HillAdvice[];
}

export interface AdviceOptions {
  // Máy chủ đã có khóa Gemini
  isEnabled: boolean;
  // Gợi ý AI tự soạn sáng thứ Hai tuần này
  weekly: Advice | null;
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
