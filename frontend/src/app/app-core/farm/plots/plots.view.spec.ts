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
    entries: [],
    ...values,
  };
}

describe('hillToday', () => {
  it('gom người theo việc, bỏ người ở đồi khác', () => {
    const today: PlotsToday = {
      workers: [
        worker({ entries: [{ checkOutAt: null }] }),
        worker({ id: 'work-2', workerName: 'Bình', taskName: 'cắt cỏ', isLate: true }),
        worker({ id: 'work-3', workerName: 'Cường', plotId: 'plot-9' }),
      ],
      staff: [{ id: 'staff-1', name: 'Người A', plotId: 'plot-1', kind: 'other', note: 'Sửa bơm' }],
    };

    const jobs = hillToday(HILL, today);

    expect(jobs.map(({ task, isLate }) => [task, isLate])).toEqual([
      ['Cắt cỏ', true],
      ['Sửa bơm', false],
    ]);
    expect(jobs[0].people.map(({ name, state }) => [name, state])).toEqual([
      ['An', 'working'],
      ['Bình', 'waiting'],
    ]);
    expect(jobs[1].people[0].state).toBeUndefined();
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

  it('báo xong rồi thì là Đã xong dù quên bấm Về', () => {
    const today = {
      workers: [worker({ status: 'done', isLate: true, entries: [{ checkOutAt: null }] })],
      staff: [],
    };

    const [job] = hillToday(HILL, today);

    expect(job.people[0].state).toBe('done');
    expect(job.isLate).toBe(false);
  });
});
