import { basisText, hillRow } from './advice.view';
import { HillAdvice } from './guides.type';

const HILL: HillAdvice = {
  hillId: 'hill-1',
  hillName: 'Đồi 1',
  stageName: 'Ra hoa',
  plotId: 'plot-1',
  state: 'todo',
  taskName: 'Tỉa cành',
  taskKind: 'pruning',
  why: 'Tới lúc.',
  startDate: '2026-12-31',
  endDate: '2027-01-02',
  source: 'guide',
};

describe('hillRow', () => {
  it('ghi ngày làm và nguồn của gợi ý', () => {
    expect(hillRow(HILL).foot).toBe('31/12 đến 02/01. Theo Cẩm nang');
    expect(hillRow({ ...HILL, endDate: null, source: 'ai' }).foot).toBe(
      '31/12. AI gợi ý, chưa kiểm chứng',
    );
    expect(hillRow({ ...HILL, startDate: null, endDate: null }).foot).toBe('Theo Cẩm nang');
    expect(hillRow({ ...HILL, state: 'assigned' }).foot).toBe('Đã giao, chưa xong. Theo Cẩm nang');
  });

  it('đồi chưa chọn giai đoạn thì nhắc chọn trước', () => {
    expect(hillRow({ ...HILL, state: 'no_stage', taskName: '', why: '' }).reason).toContain(
      'chưa chọn giai đoạn',
    );
  });
});

describe('basisText', () => {
  it('nói rõ khi chưa có nhật ký hoặc dự báo', () => {
    const advice = {
      question: '',
      intro: '',
      askedOn: '2026-12-30',
      isLogHidden: false,
      hills: [],
    };
    expect(basisText({ ...advice, logUntil: '2026-12-28', forecastUntil: '2027-01-05' })).toBe(
      'Dựa trên: nhật ký tới ngày 28/12, dự báo tới ngày 05/01.',
    );
    expect(basisText({ ...advice, logUntil: null, forecastUntil: null })).toBe(
      'Dựa trên: chưa có nhật ký, không có dự báo thời tiết.',
    );
  });
});
