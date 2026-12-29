import { Component, computed, inject, linkedSignal, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { MoneyItem, MoneyList } from '~/shared/money-list/money-list';
import { moneySourceText } from '~/shared/money-source/money-source';
import { periodOf, PeriodUnit } from '~/shared/period';
import { PeriodPicker } from '~/shared/period-picker/period-picker';
import { vnToday } from '~/shared/vn-time';

import { ExpensesService } from '../expenses.service';
import { CostSummary } from '../module/cost-summary/cost-summary';

// Tổng chi phí của vườn theo ngày, tháng, năm. Mọi số tổng do BE tính
@Component({
  imports: [CostSummary, EmptyState, Icon, MoneyList, PeriodPicker, RouterLink],
  selector: 'app-expenses-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);
  private readonly expensesService = inject(ExpensesService);

  protected readonly text = VI.expenses;
  protected readonly common = VI.common;
  protected readonly canCreate = computed(() => this.auth.can('finance.expenses', 'create'));
  protected readonly canUpdate = computed(() => this.auth.can('finance.expenses', 'update'));
  protected readonly canDelete = computed(() => this.auth.can('finance.expenses', 'delete'));

  protected readonly unit = signal<PeriodUnit>('month');
  protected readonly date = signal(vnToday());
  private readonly period = computed(() => periodOf(this.unit(), this.date()), {
    equal: (a, b) => a.from === b.from && a.to === b.to,
  });
  // Đổi kỳ thì về trang 1
  protected readonly page = linkedSignal({ source: this.period, computation: () => 1 });

  protected readonly summary = this.expensesService.getSummary(this.period);
  protected readonly expenses = this.expensesService.getExpenses(this.period, this.page);
  protected readonly errorMessage = computed(() => {
    const error = this.summary.error() ?? this.expenses.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  protected readonly unpricedCount = computed(() =>
    this.summary.hasValue() ? this.summary.value().supplies.unpricedCount : 0,
  );
  protected readonly items = computed<MoneyItem[]>(() =>
    this.expenses.hasValue()
      ? this.expenses.value().items.map((expense) => ({
          id: expense.id,
          date: expense.spentOn,
          title: expense.note,
          detail: `${moneySourceText(expense)} · ${expense.createdByName}`,
          amount: expense.amount,
          editLink: this.canUpdate() ? `/finance/expenses/process/${expense.id}` : undefined,
        }))
      : [],
  );
  protected readonly hasMore = computed(
    () => this.expenses.hasValue() && this.expenses.value().hasMore,
  );

  protected readonly isBusy = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);

  protected async remove(id: string): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.actionError.set(undefined);
    try {
      // Bước 2: Xóa
      await this.expensesService.remove(id);
    } catch (error) {
      this.actionError.set(apiErrorMessage(error));
    } finally {
      // Bước 3: Tải lại tổng và danh sách
      this.isBusy.set(false);
      this.summary.reload();
      this.expenses.reload();
    }
  }
}
