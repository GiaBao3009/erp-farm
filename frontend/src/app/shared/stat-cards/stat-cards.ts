import { Component, input } from '@angular/core';

import { Icon, IconName } from '~/shared/icon/icon';

export interface StatCard {
  label: string;
  // Số tiền thì truyền chữ đã định dạng, hiện nhỏ hơn cho vừa thẻ
  value: number | string;
  // Số đứng sau dấu gạch: 4 / 5
  total?: number;
  note: string;
  icon: IconName;
  tone: 'success' | 'info' | 'danger' | 'warning';
}

// Hàng thẻ số ở đầu màn hình
@Component({
  imports: [Icon],
  selector: 'app-stat-cards',
  styleUrl: './stat-cards.scss',
  templateUrl: './stat-cards.html',
})
export class StatCards {
  readonly cards = input.required<StatCard[]>();

  protected isText(card: StatCard): boolean {
    return typeof card.value === 'string';
  }
}
