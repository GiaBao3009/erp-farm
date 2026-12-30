import { Hill, PlotsToday, WorkerToday } from './plots.type';
import { hillToday } from './plots.view';

const PLOT = {
  treeCount: null,
  plantingYear: null,
  plantingMonth: null,
  age: null,
  isActive: true,
};
const HILL: Hill = {
  id: 'hill-1',
  name: 'Đồi 1',
  areaHa: null,
  missingTotal: 0,
  lastLog: null,
  plots: [{ ...PLOT, id: 'plot-1' }],
};

function worker(values: Partial<WorkerToday>): WorkerToday {
  return {
    id: 'work-1',
    workerName: 'An',
    taskName: 'Cắt cỏ',
    plotId: 'plot-1',
    status: 'in_progress',
    isLate: false,
    startedOn: null,
    ...values,
  };
}

describe('hillToday', () => {
  it('gom người theo việc, bỏ người ở đồi khác', () => {
    const today: PlotsToday = {
      workers: [
        worker({ startedOn: '2026-12-30' }),
        worker({ id: 'work-2', workerName: 'Bình', taskName: 'cắt cỏ', isLate: true }),
        worker({ id: 'work-3', workerName: 'Cường', plotId: 'plot-9' }),
      ],
      staff: [{ id: 'staff-1', name: 'Người A', plotId: 'plot-1', kind: 'other', note: 'Sửa bơm' }],
    };

    const jobs = hillToday(HILL, today);

    expect(jobs.map(({ task, names, state }) => [task, names, state])).toEqual([
      ['Cắt cỏ', ['An', 'Bình'], 'late'],
      ['Sửa bơm', ['Người A'], 'working'],
    ]);
  });

  it('tình trạng chung: giống nhau thì theo mọi người, khác nhau là đang làm', () => {
    const state = (...workers: WorkerToday[]) => hillToday(HILL, { workers, staff: [] })[0].state;
    const done = worker({ status: 'done', startedOn: '2026-12-30' });

    expect(state(worker({}), worker({ workerName: 'Bình' }))).toBe('waiting');
    expect(state(done, worker({ workerName: 'Bình' }))).toBe('working');
    expect(state(done, done)).toBe('done');
  });

  it('việc của tất cả các đồi hiện ở đồi đang canh tác, không hiện ở đồi đất rừng', () => {
    const today: PlotsToday = {
      workers: [worker({ plotId: null })],
      staff: [{ id: 'staff-1', name: 'Người A', plotId: null, kind: 'watering', note: '' }],
    };
    const forest = { ...HILL, plots: HILL.plots.map((plot) => ({ ...plot, isActive: false })) };

    expect(hillToday(HILL, today).map(({ task }) => task)).toEqual(['Cắt cỏ', 'Tưới']);
    expect(hillToday(forest, today)).toEqual([]);
  });

  it('báo xong rồi thì là Đã xong', () => {
    const today = {
      workers: [worker({ status: 'done', isLate: true, startedOn: '2026-12-30' })],
      staff: [],
    };

    expect(hillToday(HILL, today)[0].state).toBe('done');
  });
});
