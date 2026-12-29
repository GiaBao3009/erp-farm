import { Component, computed, inject, linkedSignal, signal } from '@angular/core';
import { form, FormField } from '@angular/forms/signals';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { CapitalService } from '~/shared/capital/capital.service';
import { CAPITAL_KINDS } from '~/shared/capital/capital.type';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { periodOf, PeriodUnit } from '~/shared/period';
import { PeriodPicker } from '~/shared/period-picker/period-picker';
import { vnToday } from '~/shared/vn-time';
import { VndPipe } from '~/shared/vnd-pipe';

import { groupByDay } from '../book.view';
import { LedgerService } from '../ledger.service';
import { BookKind, Direction, FARM_KINDS } from '../ledger.type';
import { BookDay } from '../module/book-day/book-day';

// Sổ ghi (Hy chốt 29/12/2026): mọi tiền vào, tiền ra của vườn, xếp theo ngày như nhật ký
@Component({
  imports: [BookDay, EmptyState, FormField, Icon, PeriodPicker, RouterLink, VndPipe],
  selector: 'app-ledger-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);
  private readonly ledgerService = inject(LedgerService);

  protected readonly text = VI.book;
  protected readonly capitalText = VI.capital;
  protected readonly common = VI.common;
  protected readonly kinds: readonly BookKind[] = [...CAPITAL_KINDS, ...FARM_KINDS];
  protected readonly directions: readonly { key: Direction | ''; label: string }[] = [
    { key: '', label: VI.capital.all },
    { key: 'income', label: VI.capital.income },
    { key: 'spending', label: VI.capital.spending },
  ];
  protected readonly canCreate = computed(() => this.auth.can('capital.ledger', 'create'));
  protected readonly canDelete = computed(() => this.auth.can('capital.ledger', 'delete'));

  protected readonly units: readonly PeriodUnit[] = ['month', 'year'];
  protected readonly unit = signal<PeriodUnit>('month');
  protected readonly date = signal(vnToday());
  private readonly period = computed(() => periodOf(this.unit(), this.date()));

  protected readonly direction = signal<Direction | ''>('');
  // Đổi vào, ra thì xem lại mọi loại, để không ra danh sách trống khó hiểu
  protected readonly kind = linkedSignal<Direction | '', BookKind | ''>({
    source: this.direction,
    computation: () => '',
  });
  protected readonly kindField = form(this.kind);
  private readonly filter = computed(() => ({ direction: this.direction(), kind: this.kind() }));
  // Đổi tháng hoặc bộ lọc thì về trang 1
  protected readonly page = linkedSignal({
    source: () => ({ period: this.period(), filter: this.filter() }),
    computation: () => 1,
  });

  protected readonly month = inject(CapitalService).getMonth(this.period);
  protected readonly book = this.ledgerService.getBook(this.period, this.filter, this.page);
  protected readonly errorMessage = computed(() => {
    const error = this.book.error();
    return error ? apiErrorMessage(error) : undefined;
  });
  protected readonly days = computed(() =>
    this.book.hasValue()
      ? groupByDay(this.book.value().items, vnToday(), (screen, action) =>
          this.auth.can(screen, action),
        )
      : [],
  );
  protected readonly hasMore = computed(() => this.book.hasValue() && this.book.value().hasMore);

  protected readonly isBusy = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);

  protected chooseDirection(direction: Direction | ''): void {
    this.direction.set(direction);
  }

  protected async remove(id: string): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.actionError.set(undefined);
    try {
      // Bước 2: Xóa
      await this.ledgerService.remove(id);
    } catch (error) {
      this.actionError.set(apiErrorMessage(error));
    } finally {
      // Bước 3: Tải lại tổng và danh sách
      this.isBusy.set(false);
      this.month.reload();
      this.book.reload();
    }
  }
}
