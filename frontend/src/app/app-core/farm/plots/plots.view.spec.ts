import { Hill, PlotsToday, WorkerToday } from './plots.type';
import { hillToday } from './plots.view';

const PLOT = {
  hillId: 'hill-1',
  areaHa: null,
  treeCount: null,
  plantingYear: null,
  isActive: true,
};
const HILL: Hill = {
  id: 'hill-1',
  name: 'Đồi 1',
  areaHa: null,
  plots: [{ ...PLOT, id: 'plot-1', name: 'Lô 1' }],
};

function worker(values: Partial<WorkerToday>): WorkerToday {
  return {
    id: 'work-1',
    workerName: 'An',
    taskName: 'Cắt cỏ',
    plotId: 'plot-1',
    plotName: 'Lô 1',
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

    expect(jobs.map(({ task, plotName, isLate }) => [task, plotName, isLate])).toEqual([
      ['Cắt cỏ', undefined, true],
      ['Sửa bơm', undefined, false],
    ]);
    expect(jobs[0].people.map(({ name, state }) => [name, state])).toEqual([
      ['An', 'working'],
      ['Bình', 'waiting'],
    ]);
    expect(jobs[1].people[0].state).toBeUndefined();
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
