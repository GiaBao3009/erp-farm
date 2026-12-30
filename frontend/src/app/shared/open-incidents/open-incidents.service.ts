import { httpResource } from '@angular/common/http';
import { computed, Service, signal } from '@angular/core';

import { asScreen } from '../screen-code';

// Số sự cố chưa xử lý trên thẻ Sự cố. Khung app bật khi mở Đồi canh tác,
// màn Sự cố gọi reload() khi vừa báo, xử lý, mở lại hoặc xóa
@Service()
export class OpenIncidentsService {
  private readonly isWatching = signal(false);
  private readonly open = httpResource<{ count: number }>(() =>
    this.isWatching()
      ? { url: '/api/incidents/reports/open-count', headers: asScreen('incidents.reports') }
      : undefined,
  );

  // 0 cả khi chưa tải được: thẻ chỉ không có số, vẫn mở được
  readonly count = computed(() => (this.open.hasValue() ? this.open.value().count : 0));

  watch(isWatching: boolean): void {
    this.isWatching.set(isWatching);
  }

  reload(): void {
    this.open.reload();
  }
}
