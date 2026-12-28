import { DatePipe } from '@angular/common';
import { Component, effect, input, output, signal } from '@angular/core';

import { VI } from '../i18n/vi';
import { VndPipe } from '../vnd-pipe';

export interface MoneyItem {
  id: string;
  date: string;
  title: string;
  // Dòng nhỏ dưới tên, trống thì chỉ hiện ngày
  detail: string;
  amount: string;
}

// Danh sách các khoản tiền: tên, ngày, số tiền, nút xóa có hỏi lại
@Component({
  imports: [DatePipe, VndPipe],
  selector: 'app-money-list',
  styleUrl: './money-list.scss',
  templateUrl: './money-list.html',
})
export class MoneyList {
  readonly items = input.required<readonly MoneyItem[]>();
  readonly canDelete = input(false);
  readonly isBusy = input(false);
  readonly deleted = output<string>();

  protected readonly text = VI.moneyList;
  protected readonly common = VI.common;
  protected readonly confirmingId = signal<string | undefined>(undefined);

  constructor() {
    // Danh sách tải lại thì đóng câu hỏi
    effect(() => {
      this.items();
      this.confirmingId.set(undefined);
    });
  }
}
