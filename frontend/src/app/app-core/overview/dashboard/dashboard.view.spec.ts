import { DayWork } from './dashboard.type';
import { groupJobs, hillViews } from './dashboard.view';

const TODAY = '2026-12-27';

function work(change: Partial<DayWork>): DayWork {
  return {
    id: 'work-1',
    workerName: 'Tuấn',
    taskName: 'Cắt cỏ',
    plotId: 'plot-1',
    hillName: 'Đồi 1',
    startDate: '2026-12-26',
    endDate: '2026-12-29',
    status: 'in_progress',
    isLate: false,
    startedOn: null,
    ...change,
  };
}

describe('groupJobs', () => {
  it('gom người cùng việc, bỏ việc đã xong, hạn gần lên đầu', () => {
    const jobs = groupJobs(
      [
        work({}),
        work({ workerName: 'An', taskName: 'cắt cỏ' }),
        work({ workerName: 'Bình', taskName: 'Tưới', endDate: TODAY }),
        work({ workerName: 'Cường', taskName: 'Bón phân', endDate: '2026-12-24', isLate: true }),
        work({ workerName: 'Dũng', status: 'done' }),
      ],
      TODAY,
    );

    expect(jobs.map(({ taskName, due, days }) => [taskName, due, days])).toEqual([
      ['Bón phân', 'late', 3],
      ['Tưới', 'today', 0],
      ['Cắt cỏ', 'upcoming', 2],
    ]);
    expect(jobs[2].workerNames).toEqual(['Tuấn', 'An']);
  });
});

describe('hillViews', () => {
  it('lấy tình trạng gấp nhất, đồi không có lô đang dùng là chưa canh tác', () => {
    const jobs = groupJobs(
      [
        work({}),
        work({ taskName: 'Tưới', endDate: '2026-12-26', isLate: true }),
        work({ hillName: 'Đồi 2', plotId: 'plot-2' }),
      ],
      TODAY,
    );
    const hills = [1, 2, 3, 5].map((mapNumber) => ({
      id: `${mapNumber}`,
      name: `Đồi ${mapNumber}`,
      mapNumber,
      activePlotCount: mapNumber === 5 ? 0 : 1,
    }));

    expect(hillViews(hills, jobs).map(({ status, jobCount }) => [status, jobCount])).toEqual([
      ['late', 1],
      ['onTime', 1],
      ['idle', 0],
      ['forest', 0],
    ]);

    // Việc của tất cả các đồi thì đồi nào đang canh tác cũng có
    const everywhere = groupJobs([work({ hillName: null, plotId: null })], TODAY);
    expect(hillViews(hills, everywhere).map(({ jobCount }) => jobCount)).toEqual([1, 1, 1, 0]);
  });
});
