import { Component, input } from '@angular/core';

import { Icon, IconName } from '~/shared/icon/icon';

export interface StatCard {
  label: string;
  value: number;
  // Số đứng sau dấu gạch: 4 / 5
  total?: number;
  note: string;
  icon: IconName;
  tone: 'success' | 'info' | 'danger' | 'warning';
}

// Hàng thẻ số ở đầu màn hình
@Component({
  imports: [Icon],
  selector: 'app-dashboard-stat-cards',
  styleUrl: './stat-cards.scss',
  templateUrl: './stat-cards.html',
})
export class StatCards {
  readonly cards = input.required<StatCard[]>();
}
