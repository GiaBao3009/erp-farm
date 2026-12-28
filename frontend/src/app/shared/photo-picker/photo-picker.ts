import { Component, input, output, signal } from '@angular/core';

import { VI } from '../i18n/vi';
import { Icon } from '../icon/icon';
import { ShrunkPhoto, shrinkPhoto } from '../shrink-photo';

// Nút chụp hoặc chọn ảnh có sẵn. Ảnh được thu nhỏ ngay trên máy rồi mới trả ra
@Component({
  imports: [Icon],
  selector: 'app-photo-picker',
  styleUrl: './photo-picker.scss',
  templateUrl: './photo-picker.html',
})
export class PhotoPicker {
  readonly label = input.required<string>();
  readonly isPrimary = input(false);
  readonly picked = output<ShrunkPhoto>();

  protected readonly text = VI.photo;
  protected readonly isReading = signal(false);
  protected readonly error = signal<string | undefined>(undefined);

  protected async read(input: HTMLInputElement): Promise<void> {
    const file = input.files?.[0];
    // Chọn lại đúng ảnh cũ thì trình duyệt vẫn báo có thay đổi
    input.value = '';
    if (!file) return;
    // Bước 1: Thu nhỏ ảnh trên máy
    this.isReading.set(true);
    this.error.set(undefined);
    try {
      this.picked.emit(await shrinkPhoto(file));
    } catch {
      // Bước 2: File không phải ảnh, hoặc máy không đọc được loại ảnh này
      this.error.set(this.text.invalid);
    } finally {
      this.isReading.set(false);
    }
  }
}
