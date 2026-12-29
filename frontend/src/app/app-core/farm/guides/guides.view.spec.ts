import { Guide } from './guides.type';
import { hillGuide, stageChoices } from './guides.view';

const GUIDE: Guide = {
  stages: [
    { id: 'young', name: 'Cây con năm 4', treeGroup: 'young' },
    { id: 'first', name: 'Phục hồi', treeGroup: 'fruiting' },
    { id: 'last', name: 'Trước thu hoạch', treeGroup: 'fruiting' },
  ],
  tasks: [
    { id: 'prune', stageId: 'first', name: 'Tỉa cành', kind: 'pruning', note: '' },
    { id: 'lime', stageId: 'first', name: 'Bón vôi', kind: 'fertilizing', note: '' },
    { id: 'other', stageId: 'last', name: 'Xem trái', kind: 'other', note: '' },
  ],
  hills: [
    {
      hillId: 'a',
      hillName: 'Đồi 1',
      stageId: 'first',
      startedOn: '2026-12-01',
      isByAge: false,
      age: null,
    },
    {
      hillId: 'b',
      hillName: 'Đồi 2',
      stageId: 'last',
      startedOn: '2026-12-01',
      isByAge: false,
      age: null,
    },
    {
      hillId: 'c',
      hillName: 'Đồi 3',
      stageId: 'young',
      startedOn: '2026-12-01',
      isByAge: false,
      age: null,
    },
    { hillId: 'd', hillName: 'Đồi 4', stageId: null, startedOn: null, isByAge: false, age: null },
  ],
  progress: [
    { hillId: 'a', taskId: 'prune', doneCount: 2, lastDoneOn: '2026-12-20', isAssigned: false },
    { hillId: 'b', taskId: 'other', doneCount: 0, lastDoneOn: null, isAssigned: true },
  ],
};

describe('hillGuide', () => {
  it('chỉ lấy việc của giai đoạn đồi đang ở, kèm số lần đã làm', () => {
    const view = hillGuide(GUIDE, 'a')!;
    expect(view.tasks.map(({ id, doneCount }) => [id, doneCount])).toEqual([
      ['prune', 2],
      ['lime', 0],
    ]);
  });

  it('cây cho trái hết vụ thì quay lại đầu, cây con năm cuối thì không đoán', () => {
    expect(hillGuide(GUIDE, 'a')?.nextStage?.id).toBe('last');
    expect(hillGuide(GUIDE, 'b')?.nextStage?.id).toBe('first');
    expect(hillGuide(GUIDE, 'c')?.nextStage).toBeUndefined();
  });

  it('chưa chọn giai đoạn thì chưa có việc, không có mã đồi thì lấy đồi đầu', () => {
    expect(hillGuide(GUIDE, 'd')?.tasks).toEqual([]);
    expect(hillGuide(GUIDE, undefined)?.hillId).toBe('a');
  });
});

describe('stageChoices', () => {
  const ids = (hill: Parameters<typeof stageChoices>[1]) =>
    stageChoices(GUIDE.stages, hill).map(({ id }) => id);
  const age = { yearNumber: 4, years: 3, months: 2 };

  it('chưa biết tháng trồng thì chọn được mọi giai đoạn', () => {
    expect(ids({ age: null, isByAge: false, stageId: null })).toEqual(['young', 'first', 'last']);
  });

  it('biết tháng trồng thì cây con chỉ còn giai đoạn của tuổi đó', () => {
    expect(ids({ age, isByAge: true, stageId: 'young' })).toEqual(['young', 'first', 'last']);
    expect(ids({ age, isByAge: true, stageId: 'khac' })).toEqual(['first', 'last']);
    expect(ids({ age, isByAge: false, stageId: null })).toEqual(['first', 'last']);
  });
});
