import { NgTemplateOutlet } from '@angular/common';
import { Component, effect, input, output, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';

import { LineView } from '../../book.view';

// Các khoản trong một ngày của Sổ ghi
@Component({
  imports: [Icon, NgTemplateOutlet, RouterLink],
  selector: 'app-ledger-book-day',
  styleUrl: './book-day.scss',
  templateUrl: './book-day.html',
})
export class BookDay {
  readonly lines = input.required<readonly LineView[]>();
  readonly canDelete = input.required<boolean>();
  readonly isBusy = input.required<boolean>();
  readonly deleted = output<string>();

  protected readonly text = VI.moneyList;
  protected readonly common = VI.common;
  protected readonly confirmingKey = signal<string | undefined>(undefined);

  constructor() {
    // Danh sách tải lại thì đóng câu hỏi
    effect(() => {
      this.lines();
      this.confirmingKey.set(undefined);
    });
  }

  protected remove({ ownId }: LineView): void {
    if (ownId) this.deleted.emit(ownId);
  }
}
