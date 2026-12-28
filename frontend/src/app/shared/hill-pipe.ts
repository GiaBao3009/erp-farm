import { Pipe, PipeTransform } from '@angular/core';

import { VI } from '~/shared/i18n/vi';

// Giá trị trong ô chọn đồi khi việc làm cho tất cả các đồi. Máy chủ nhận null
export const ALL_HILLS = 'all';

export function toPlotId(choice: string): string | null {
  return choice === ALL_HILLS ? null : choice;
}

// Tên đồi khi ghép chữ trong file .ts. null là tất cả các đồi
export function hillText(hillName: string | null): string {
  return hillName ?? VI.common.allHills;
}

// Hiện tên đồi của một việc: null thành "Tất cả các đồi"
@Pipe({ name: 'hill' })
export class HillPipe implements PipeTransform {
  transform(hillName: string | null): string {
    return hillText(hillName);
  }
}
