import { provideHttpClient } from '@angular/common/http';
import {
  HttpTestingController,
  provideHttpClientTesting,
  TestRequest,
} from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';

import { vnToday } from '~/shared/vn-time';

import { AttendanceStore } from './attendance.store';
import { DayItem, QueuedTick } from './attendance.type';

const URL = '/api/labor/attendance';
const today = vnToday();

const ITEM: DayItem = {
  id: 'work-1',
  workerName: 'Tuấn',
  taskName: 'Cắt cỏ',
  taskKind: 'mowing',
  plotId: 'plot-1',
  hillName: 'Đồi 1',
  startDate: '2026-12-14',
  endDate: '2099-12-31',
  status: 'in_progress',
  isLate: false,
  note: '',
  startedOn: null,
  photoId: null,
  supplies: [],
};

describe('AttendanceStore', () => {
  let http: HttpTestingController;

  function open(): AttendanceStore {
    TestBed.resetTestingModule();
    TestBed.configureTestingModule({
      providers: [AttendanceStore, provideHttpClient(), provideHttpClientTesting()],
    });
    http = TestBed.inject(HttpTestingController);
    const store = TestBed.inject(AttendanceStore);
    TestBed.tick();
    return store;
  }

  // Chờ promise chạy xong rồi để Angular cập nhật
  async function settle(): Promise<void> {
    await new Promise((resolve) => setTimeout(resolve));
    TestBed.tick();
  }

  async function loadDay(items: DayItem[] = [ITEM]): Promise<void> {
    http.expectOne(URL).flush(items);
    await settle();
  }

  function savedStart(request: TestRequest) {
    const { id } = request.request.body as { id: string };
    return { id, workOrderId: ITEM.id, workDate: today };
  }

  function queued(): QueuedTick[] {
    return JSON.parse(localStorage.getItem('attendance-queue:') ?? '[]') as QueuedTick[];
  }

  beforeEach(() => localStorage.clear());

  it('bấm vào làm thì hiện ngay và gửi đúng giờ lúc bấm', async () => {
    const store = open();
    await loadDay();
    const before = Date.now();
    store.checkIn(store.items()[0]);

    expect(store.items()[0].startedOn).toBe(today);
    expect(store.items()[0].isWaiting).toBe(true);
    const request = http.expectOne(`${URL}/entries`);
    const sentAt = Date.parse((request.request.body as { checkInAt: string }).checkInAt);
    expect(sentAt).toBeGreaterThanOrEqual(before);
    expect(sentAt).toBeLessThanOrEqual(Date.now());

    request.flush(savedStart(request));
    await settle();
    expect(store.waitingCount()).toBe(0);
    expect(store.items()[0].startedOn).toBe(today);
    expect(store.items()[0].isWaiting).toBeUndefined();
  });

  it('mất sóng rồi tắt app: mở lại thì tự gửi, giữ nguyên giờ và mã cũ', async () => {
    let store = open();
    await loadDay();
    store.checkIn(store.items()[0]);
    http.expectOne(`${URL}/entries`).error(new ProgressEvent('error'));
    await settle();
    expect(store.waitingCount()).toBe(1);
    const [checkIn] = queued();

    // Mở lại khi vẫn mất sóng: thấy danh sách đã lưu kèm lượt vừa bấm
    store = open();
    http.expectOne(URL).error(new ProgressEvent('error'));
    await settle();
    expect(store.items()[0].workerName).toBe('Tuấn');
    expect(store.items()[0].startedOn).toBe(today);

    // Có sóng lại: gửi đúng giờ và mã cũ
    const request = http.expectOne(`${URL}/entries`);
    expect(request.request.body).toEqual({
      id: checkIn.id,
      workOrderId: ITEM.id,
      checkInAt: checkIn.checkInAt,
    });
    request.flush(savedStart(request));
    await settle();
    expect(queued()).toEqual([]);
  });

  it('bản app cũ còn lượt Về trong máy thì bỏ qua', () => {
    localStorage.setItem('attendance-queue:', JSON.stringify([{ type: 'checkOut', ids: ['a'] }]));
    expect(open().waitingCount()).toBe(0);
  });

  it('BE từ chối thì báo tên người và không gửi lại mãi', async () => {
    const store = open();
    await loadDay();
    store.checkIn(store.items()[0]);
    http
      .expectOne(`${URL}/entries`)
      .flush({ message: 'Người này đang làm' }, { status: 409, statusText: 'Conflict' });
    await settle();

    expect(store.rejected()).toEqual(['Tuấn: Người này đang làm']);
    expect(store.waitingCount()).toBe(0);
  });

  it('hết quyền hoặc máy chủ lỗi thì giữ lại, không bỏ mất giờ', async () => {
    for (const status of [403, 500]) {
      localStorage.clear();
      const store = open();
      await loadDay();
      store.checkIn(store.items()[0]);
      http.expectOne(`${URL}/entries`).flush(null, { status, statusText: 'Error' });
      await settle();
      expect(store.waitingCount()).toBe(1);
    }
  });

  it('sáng hôm sau mất sóng vẫn thấy người còn việc, tính lại quá hạn', async () => {
    const late = { ...ITEM, endDate: '2026-12-14', startedOn: '2026-12-14' };
    const done = { ...ITEM, id: 'work-2', status: 'done' };
    localStorage.setItem(
      'attendance-day:',
      JSON.stringify({ date: '2026-12-14', items: [late, done] }),
    );
    const store = open();
    http.expectOne(URL).error(new ProgressEvent('error'));
    await settle();

    expect(store.items().map(({ id, isLate }) => [id, isLate])).toEqual([['work-1', true]]);
    expect(store.items()[0].startedOn).toBe('2026-12-14');
  });
});
