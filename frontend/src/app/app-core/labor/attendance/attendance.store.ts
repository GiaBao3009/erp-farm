import { HttpErrorResponse } from '@angular/common/http';
import {
  computed,
  DestroyRef,
  effect,
  inject,
  linkedSignal,
  Service,
  signal,
  untracked,
} from '@angular/core';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { createRequestId } from '~/shared/request-id';
import { vnDate, vnToday } from '~/shared/vn-time';

import { AttendanceService } from './attendance.service';
import { AttendanceEntry, DayItem, DayState, QueuedTick } from './attendance.type';

const RETRY_EVERY = 20_000;

interface SavedDay {
  date: string;
  items: DayItem[];
}

// Danh sách của một ngày và hàng chờ các lượt chấm. Ngoài vườn hay mất sóng nên mỗi lượt chấm
// được lưu vào máy trước, kèm giờ lúc bấm, rồi mới gửi. Gửi không được thì giữ lại và tự gửi lại.
// Khai báo ở `providers` của màn hình, nên chỉ chạy khi màn hình đang mở.
@Service({ autoProvided: false })
export class AttendanceStore {
  private readonly attendanceService = inject(AttendanceService);
  // Mỗi tài khoản một hàng chờ, người khác đăng nhập cùng máy không gửi thay
  private readonly userId = inject(AuthService).user()?.id ?? '';
  private readonly queueKey = `attendance-queue:${this.userId}`;
  private readonly savedDayKey = `attendance-day:${this.userId}`;

  readonly today = signal(vnToday());
  // Để app mở qua đêm thì sáng ra tự nhảy sang ngày mới
  readonly date = linkedSignal(() => this.today());
  readonly isToday = computed(() => this.date() === this.today());
  readonly day = this.attendanceService.getDay(this.date);

  private readonly queue = signal<QueuedTick[]>(readJson<QueuedTick[]>(this.queueKey) ?? []);
  readonly waitingCount = computed(() => this.queue().length);
  // Lượt chấm BE từ chối, phải cho tổ trưởng biết để nhập lại
  readonly rejected = signal<string[]>([]);

  // Chưa tải được thì dùng danh sách lưu lần trước
  private readonly savedItems = computed(() =>
    this.day.hasValue() ? this.day.value() : this.readSavedDay(this.date(), this.today()),
  );
  readonly items = computed(() => applyQueue(this.savedItems() ?? [], this.queue(), this.date()));
  readonly hasItems = computed(() => this.savedItems() !== undefined);

  private isSending = false;
  private isDestroyed = false;

  constructor() {
    // Tải xong (hoặc lỗi) thì lưu lại danh sách hôm nay và gửi các lượt đang chờ
    effect(() => {
      if (this.day.isLoading()) return;
      if (this.day.hasValue() && this.isToday()) {
        writeJson(this.savedDayKey, { date: this.date(), items: this.day.value() });
      }
      untracked(() => void this.sendQueue());
    });

    const retry = () => {
      this.today.set(vnToday());
      void this.sendQueue();
    };
    // Mở lại app từ nền: tải lại để thấy việc người khác vừa nhập
    const resume = () => {
      if (document.visibilityState !== 'visible') return;
      retry();
      if (this.queue().length === 0) this.day.reload();
    };
    const timer = setInterval(retry, RETRY_EVERY);
    window.addEventListener('online', retry);
    document.addEventListener('visibilitychange', resume);
    inject(DestroyRef).onDestroy(() => {
      this.isDestroyed = true;
      clearInterval(timer);
      window.removeEventListener('online', retry);
      document.removeEventListener('visibilitychange', resume);
    });
  }

  checkIn(item: DayItem): void {
    this.addToQueue({
      type: 'checkIn',
      id: createRequestId(),
      workOrderId: item.id,
      checkInAt: new Date().toISOString(),
      workerName: item.workerName,
    });
  }

  checkOut(items: readonly DayItem[]): void {
    const ids = items.flatMap((item) => openEntry(item)?.id ?? []);
    if (ids.length === 0) return;
    this.addToQueue({ type: 'checkOut', ids, checkOutAt: new Date().toISOString() });
  }

  private addToQueue(tick: QueuedTick): void {
    this.setQueue([...this.queue(), tick]);
    void this.sendQueue();
  }

  private setQueue(queue: QueuedTick[]): void {
    this.queue.set(queue);
    writeJson(this.queueKey, queue);
  }

  // Gửi lần lượt theo đúng thứ tự đã bấm
  private async sendQueue(): Promise<void> {
    if (this.isSending || this.day.isLoading()) return;
    this.isSending = true;
    let needsReload = false;
    try {
      for (let tick = this.queue()[0]; tick; tick = this.queue()[0]) {
        try {
          // Bước 1: Gửi, ghi kết quả vào danh sách đang hiện
          const entries = await this.attendanceService.sendTick(tick);
          // Đã rời màn hình thì để nguyên hàng chờ, lần mở sau gửi lại không bị trùng
          if (this.isDestroyed) return;
          if (this.day.hasValue()) {
            this.day.update((items) => mergeEntries(items ?? [], entries, this.date()));
          } else {
            needsReload = true;
          }
        } catch (error) {
          // Bước 2: Mất mạng, máy chủ lỗi, hết phiên thì giữ lại. BE từ chối thì báo và bỏ ra
          if (this.isDestroyed || !isRejected(error)) return;
          const name = tick.type === 'checkIn' ? `${tick.workerName}: ` : '';
          this.rejected.update((list) => [...list, name + apiErrorMessage(error)]);
          needsReload = true;
        }
        // Bước 3: Lấy lượt này ra khỏi hàng chờ
        this.setQueue(this.queue().slice(1));
      }
    } finally {
      this.isSending = false;
      if (needsReload && !this.isDestroyed) this.day.reload();
    }
  }

  private readSavedDay(date: string, today: string): DayItem[] | undefined {
    const saved = readJson<SavedDay>(this.savedDayKey);
    if (saved?.date === date) return saved.items;
    if (!saved || date !== today) return undefined;
    // Danh sách lưu từ hôm trước: việc chưa xong vẫn làm tiếp hôm nay
    return saved.items
      .filter((item) => item.status === 'in_progress')
      .map((item) => ({ ...item, isLate: item.endDate < date, entries: [] }));
  }
}

export function openEntry(item: DayItem): AttendanceEntry | undefined {
  return item.entries.find((entry) => entry.checkOutAt === null);
}

export function dayState(item: DayItem): DayState {
  if (openEntry(item)) return 'working';
  if (item.status !== 'in_progress') return 'done';
  return item.entries.length > 0 ? 'left' : 'waiting';
}

// Hiện ngay lượt vừa bấm, không chờ BE trả lời
export function applyQueue(
  items: readonly DayItem[],
  queue: readonly QueuedTick[],
  date: string,
): DayItem[] {
  return items.map((item) => {
    const entries = [...item.entries];
    for (const tick of queue) {
      if (tick.type === 'checkIn') {
        const isNew = !entries.some((entry) => entry.id === tick.id);
        if (tick.workOrderId === item.id && vnDate(tick.checkInAt) === date && isNew) {
          entries.push({
            id: tick.id,
            workOrderId: item.id,
            workDate: date,
            checkInAt: tick.checkInAt,
            checkOutAt: null,
            isTimeEdited: false,
            isWaiting: true,
          });
        }
        continue;
      }
      entries.forEach((entry, index) => {
        if (entry.checkOutAt === null && tick.ids.includes(entry.id)) {
          entries[index] = { ...entry, checkOutAt: tick.checkOutAt, isWaiting: true };
        }
      });
    }
    return { ...item, entries };
  });
}

// Thay lượt chờ gửi bằng lượt BE đã lưu. Bỏ qua lượt của ngày khác ngày đang xem
function mergeEntries(
  items: readonly DayItem[],
  saved: readonly AttendanceEntry[],
  date: string,
): DayItem[] {
  return items.map((item) => {
    const own = saved.filter((entry) => entry.workOrderId === item.id && entry.workDate === date);
    const kept = item.entries.filter((entry) => !own.some(({ id }) => id === entry.id));
    const entries = [...kept, ...own];
    entries.sort((a, b) => a.checkInAt.localeCompare(b.checkInAt));
    return { ...item, entries };
  });
}

function isRejected(error: unknown): boolean {
  if (!(error instanceof HttpErrorResponse)) return false;
  const { status } = error;
  return status >= 400 && status < 500 && ![401, 403, 408, 429].includes(status);
}

function readJson<T>(key: string): T | undefined {
  const text = localStorage.getItem(key);
  return text ? (JSON.parse(text) as T) : undefined;
}

function writeJson(key: string, value: unknown): void {
  localStorage.setItem(key, JSON.stringify(value));
}
