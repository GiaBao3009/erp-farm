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
  entries: [],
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
    http.expectOne(`${URL}?date=${today}`).flush(items);
    await settle();
  }

  function savedEntry(request: TestRequest, checkOutAt: string | null = null) {
    const { id, checkInAt } = request.request.body as { id: string; checkInAt: string };
    return {
      id,
      workOrderId: ITEM.id,
      workDate: today,
      checkInAt,
      checkOutAt,
      isTimeEdited: false,
    };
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

    expect(store.items()[0].entries[0].isWaiting).toBe(true);
    const request = http.expectOne(`${URL}/entries`);
    const sentAt = Date.parse((request.request.body as { checkInAt: string }).checkInAt);
    expect(sentAt).toBeGreaterThanOrEqual(before);
    expect(sentAt).toBeLessThanOrEqual(Date.now());

    request.flush(savedEntry(request));
    await settle();
    expect(store.waitingCount()).toBe(0);
    expect(store.items()[0].entries).toHaveLength(1);
    expect(store.items()[0].entries[0].isWaiting).toBeUndefined();
  });

  it('mất sóng rồi tắt app: mở lại thì tự gửi, giữ nguyên giờ và mã cũ', async () => {
    let store = open();
    await loadDay();
    store.checkIn(store.items()[0]);
    http.expectOne(`${URL}/entries`).error(new ProgressEvent('error'));
    await settle();
    store.checkOut(store.items());
    http.expectOne(`${URL}/entries`).error(new ProgressEvent('error'));
    await settle();
    expect(store.waitingCount()).toBe(2);
    const [checkIn, checkOut] = queued();

    // Mở lại khi vẫn mất sóng: thấy danh sách đã lưu kèm giờ vừa chấm
    store = open();
    http.expectOne(`${URL}?date=${today}`).error(new ProgressEvent('error'));
    await settle();
    expect(store.items()[0].workerName).toBe('Tuấn');
    expect(store.items()[0].entries[0].checkOutAt).not.toBeNull();

    // Có sóng lại: gửi lượt vào trước, lượt về sau
    const first = http.expectOne(`${URL}/entries`);
    expect(first.request.body).toMatchObject({
      id: (checkIn as { id: string }).id,
      checkInAt: (checkIn as { checkInAt: string }).checkInAt,
    });
    first.flush(savedEntry(first));
    await settle();
    const second = http.expectOne(`${URL}/entries/check-out`);
    expect(second.request.body).toEqual({
      ids: [(checkIn as { id: string }).id],
      checkOutAt: (checkOut as { checkOutAt: string }).checkOutAt,
    });
    second.flush([]);
    await settle();
    expect(queued()).toEqual([]);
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

  it('sáng hôm sau mất sóng vẫn thấy người còn việc, chưa có giờ nào', async () => {
    const yesterday = {
      ...ITEM,
      entries: [
        {
          id: 'entry-1',
          workOrderId: ITEM.id,
          workDate: '2026-12-14',
          checkInAt: '2026-12-13T23:42:00Z',
          checkOutAt: null,
          isTimeEdited: false,
        },
      ],
    };
    const done = { ...ITEM, id: 'work-2', status: 'done' };
    localStorage.setItem(
      'attendance-day:',
      JSON.stringify({ date: '2026-12-14', items: [yesterday, done] }),
    );
    const store = open();
    http.expectOne(`${URL}?date=${today}`).error(new ProgressEvent('error'));
    await settle();

    expect(store.items().map((item) => item.id)).toEqual(['work-1']);
    expect(store.items()[0].entries).toEqual([]);
  });
});
