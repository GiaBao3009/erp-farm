import { HttpErrorResponse } from '@angular/common/http';
import { computed, DestroyRef, effect, inject, Service, signal, untracked } from '@angular/core';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { createRequestId } from '~/shared/request-id';
import { vnDate, vnToday } from '~/shared/vn-time';

import { AttendanceService } from './attendance.service';
import { DayItem, QueuedTick, SavedStart } from './attendance.type';

const RETRY_EVERY = 20_000;

interface SavedDay {
  date: string;
  items: DayItem[];
}

// Thợ khoán đang có việc và hàng chờ các lượt Vào làm. Ngoài vườn hay mất sóng nên mỗi lượt bấm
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
  readonly day = this.attendanceService.getDay();

  // Bản app cũ còn để lại lượt Về trong máy thì bỏ qua, khoán không còn giờ về
  private readonly queue = signal<QueuedTick[]>(
    (readJson<QueuedTick[]>(this.queueKey) ?? []).filter(({ type }) => type === 'checkIn'),
  );
  readonly waitingCount = computed(() => this.queue().length);
  // Lượt chấm BE từ chối, phải cho tổ trưởng biết để nhập lại
  readonly rejected = signal<string[]>([]);

  // Chưa tải được thì dùng danh sách lưu lần trước
  private readonly savedItems = computed(() =>
    this.day.hasValue() ? this.day.value() : this.readSavedDay(this.today()),
  );
  readonly items = computed(() => applyQueue(this.savedItems() ?? [], this.queue()));
  readonly hasItems = computed(() => this.savedItems() !== undefined);

  private isSending = false;
  private isDestroyed = false;

  constructor() {
    // Tải xong (hoặc lỗi) thì lưu lại danh sách hôm nay và gửi các lượt đang chờ
    effect(() => {
      if (this.day.isLoading()) return;
      if (this.day.hasValue()) {
        writeJson(this.savedDayKey, { date: untracked(this.today), items: this.day.value() });
      }
      untracked(() => void this.sendQueue());
    });

    const retry = () => {
      const today = vnToday();
      // Để app mở qua đêm thì sáng ra tải lại, việc xong hôm qua tự ẩn
      if (today !== this.today()) this.day.reload();
      this.today.set(today);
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
          const saved = await this.attendanceService.sendTick(tick);
          // Đã rời màn hình thì để nguyên hàng chờ, lần mở sau gửi lại không bị trùng
          if (this.isDestroyed) return;
          if (this.day.hasValue()) {
            this.day.update((items) => mergeStart(items ?? [], saved));
          } else {
            needsReload = true;
          }
        } catch (error) {
          // Bước 2: Mất mạng, máy chủ lỗi, hết phiên thì giữ lại. BE từ chối thì báo và bỏ ra
          if (this.isDestroyed || !isRejected(error)) return;
          const message = `${tick.workerName}: ${apiErrorMessage(error)}`;
          this.rejected.update((list) => [...list, message]);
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

  private readSavedDay(today: string): DayItem[] | undefined {
    const saved = readJson<SavedDay>(this.savedDayKey);
    if (!saved || saved.date === today) return saved?.items;
    // Danh sách lưu từ hôm trước: việc chưa xong vẫn còn, tính lại đã quá hạn chưa
    return saved.items
      .filter((item) => item.status === 'in_progress')
      .map((item) => ({ ...item, isLate: item.endDate < today }));
  }
}

// Hiện ngay lượt vừa bấm, không chờ BE trả lời
export function applyQueue(items: readonly DayItem[], queue: readonly QueuedTick[]): DayItem[] {
  return items.map((item) => {
    const tick = queue.find(({ workOrderId }) => workOrderId === item.id);
    if (!tick) return item;
    return { ...item, startedOn: item.startedOn ?? vnDate(tick.checkInAt), isWaiting: true };
  });
}

function mergeStart(items: readonly DayItem[], saved: SavedStart): DayItem[] {
  return items.map((item) =>
    item.id === saved.workOrderId ? { ...item, startedOn: item.startedOn ?? saved.workDate } : item,
  );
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
