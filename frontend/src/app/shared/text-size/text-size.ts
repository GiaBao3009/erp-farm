import { Component, inject } from '@angular/core';

import { VI } from '../i18n/vi';
import { TextSize, TextSizeService } from './text-size.service';

// Chọn cỡ chữ: Nhỏ, Vừa, Lớn
@Component({
  selector: 'app-text-size',
  styleUrl: './text-size.scss',
  templateUrl: './text-size.html',
})
export class TextSizePicker {
  protected readonly service = inject(TextSizeService);
  protected readonly text = VI.textSize;
  protected readonly sizes: readonly TextSize[] = ['small', 'medium', 'large'];
}
