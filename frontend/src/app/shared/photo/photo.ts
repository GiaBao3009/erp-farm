import { httpResource } from '@angular/common/http';
import { Component, effect, input, signal } from '@angular/core';

import { Icon, IconName } from '../icon/icon';

// Ảnh lấy từ máy chủ. Thẻ img thường không gửi được mã màn hình nên phải tải qua HttpClient.
// Chưa có ảnh, đang tải hoặc lỗi thì hiện biểu tượng
@Component({
  imports: [Icon],
  selector: 'app-photo',
  styleUrl: './photo.scss',
  templateUrl: './photo.html',
})
export class Photo {
  // null là không có ảnh
  readonly url = input.required<string | null>();
  readonly alt = input('');
  readonly icon = input<IconName>('stock');

  private readonly blob = httpResource.blob(() => this.url() ?? undefined);
  protected readonly source = signal<string | undefined>(undefined);

  constructor() {
    // Địa chỉ tạm của ảnh, đổi ảnh hoặc đóng màn hình thì trả lại bộ nhớ
    effect((onCleanup) => {
      const blob = this.blob.hasValue() ? this.blob.value() : undefined;
      const source = blob && URL.createObjectURL(blob);
      this.source.set(source);
      onCleanup(() => {
        if (source) URL.revokeObjectURL(source);
      });
    });
  }
}
