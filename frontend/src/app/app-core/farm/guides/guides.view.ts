import { TreeAge } from '~/shared/tree-age';

import { Guide, GuideStage, GuideTask, HillStage, TaskProgress } from './guides.type';

export interface TaskRow extends GuideTask {
  doneCount: number;
  lastDoneOn: string | null;
  isAssigned: boolean;
}

export interface HillGuide {
  hillId: string;
  hillName: string;
  startedOn: string | null;
  isByAge: boolean;
  age: TreeAge | null;
  stage: GuideStage | undefined;
  nextStage: GuideStage | undefined;
  tasks: TaskRow[];
}

// Ghép giai đoạn, việc và tình hình đã làm của một đồi
export function hillGuide(guide: Guide, hillId: string | undefined): HillGuide | undefined {
  const hill = guide.hills.find((item) => item.hillId === hillId) ?? guide.hills[0];
  if (!hill) return undefined;
  const stage = guide.stages.find((item) => item.id === hill.stageId);
  const progress = new Map<string, TaskProgress>(
    guide.progress
      .filter((item) => item.hillId === hill.hillId)
      .map((item) => [item.taskId, item] as const),
  );
  return {
    ...hill,
    stage,
    nextStage: stage && nextStage(guide.stages, stage),
    tasks: guide.tasks
      .filter((task) => task.stageId === stage?.id)
      .map((task) => ({
        ...task,
        doneCount: progress.get(task.id)?.doneCount ?? 0,
        lastDoneOn: progress.get(task.id)?.lastDoneOn ?? null,
        isAssigned: progress.get(task.id)?.isAssigned ?? false,
      })),
  };
}

// Những giai đoạn chọn được cho một đồi. Biết tháng trồng thì giai đoạn cây con do tuổi cây quyết định,
// nên chỉ còn đúng giai đoạn của tuổi đó và các giai đoạn cho trái
export function stageChoices(
  stages: readonly GuideStage[],
  hill: Pick<HillStage, 'age' | 'isByAge' | 'stageId'>,
): GuideStage[] {
  return stages.filter(
    ({ id, treeGroup }) =>
      treeGroup === 'fruiting' || !hill.age || (hill.isByAge && id === hill.stageId),
  );
}

// Cây con hết năm 4 thì người dùng tự chọn giai đoạn cho trái. Cây cho trái hết vụ thì quay lại đầu
function nextStage(stages: readonly GuideStage[], stage: GuideStage): GuideStage | undefined {
  const group = stages.filter(({ treeGroup }) => treeGroup === stage.treeGroup);
  const next = group[group.indexOf(stage) + 1];
  return next ?? (stage.treeGroup === 'fruiting' ? group[0] : undefined);
}
