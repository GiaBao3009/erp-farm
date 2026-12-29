import { Component, computed, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { FinishQuestion } from '~/shared/farm-work';
import { FinishBox } from '~/shared/finish-box/finish-box';
import { VI } from '~/shared/i18n/vi';
import { SalariesService } from '~/shared/salaries/salaries.service';
import { MonthSalary, PayInput } from '~/shared/salaries/salaries.type';

import { DueCard } from '../module/due-card/due-card';
import { JobWage } from '../module/job-wage/job-wage';
import { SalaryWage } from '../module/salary-wage/salary-wage';
import { WageRow } from '../module/wage-row/wage-row';
import { WorkOrdersService } from '../work-orders.service';
import { StatusInput, WorkOrderFilter } from '../work-orders.type';

type Filter = 'due' | 'unpriced' | 'doing' | 'paid';

const FILTERS: readonly Filter[] = ['due', 'unpriced', 'doing', 'paid'];
const JOB_FILTERS: Record<Filter, WorkOrderFilter> = {
  due: { status: 'done', priced: true },
  unpriced: { unpriced: true },
  doing: { status: 'in_progress', priced: true },
  paid: { status: 'paid' },
};

// Thẻ Tiền công trong Chi phí: tiền khoán và lương nằm chung một danh sách
@Component({
  imports: [DueCard, FinishBox, JobWage, RouterLink, SalaryWage, WageRow],
  selector: 'app-work-orders-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);
  private readonly workOrdersService = inject(WorkOrdersService);
  private readonly salariesService = inject(SalariesService);

  protected readonly text = VI.workOrders;
  protected readonly common = VI.common;
  protected readonly salaryText = VI.salaries;
  protected readonly canUpdate = computed(() => this.auth.can('labor.work-orders', 'update'));
  protected readonly canPaySalary = computed(() => this.auth.can('labor.salaries', 'create'));
  protected readonly canSetRate = computed(() => this.auth.can('labor.salaries', 'update'));
  protected readonly canCancelSalary = computed(() => this.auth.can('labor.salaries', 'delete'));
  protected readonly canSeeSalaries = computed(() => this.auth.can('labor.salaries', 'view'));
  protected readonly canSeeByWorker = computed(() => this.auth.can('finance.labor-costs', 'view'));

  protected readonly query = signal<{ page: number; filter: Filter }>({ page: 1, filter: 'due' });
  protected readonly orders = this.workOrdersService.getOrders(() => {
    const { page, filter } = this.query();
    return { page, filter: JOB_FILTERS[filter] };
  });
  protected readonly wages = this.workOrdersService.getWages();
  protected readonly errorMessage = computed(() => {
    const error = this.orders.error() ?? this.wages.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  // Nút lọc kèm số khoản. Đã trả thì không đếm vì ngày càng nhiều
  protected readonly filters = computed(() => {
    const wages = this.wages.hasValue() ? this.wages.value() : undefined;
    const jobs = wages?.jobs;
    const salaries = wages?.salaries;
    const counts: Partial<Record<Filter, number>> = jobs
      ? {
          due: jobs.dueCount + (salaries?.due.length ?? 0),
          unpriced: jobs.unpricedCount + (salaries?.unrated.length ?? 0),
          doing: jobs.doingCount,
        }
      : {};
    return FILTERS.map((filter) => {
      const count = counts[filter];
      const label = this.text.filters[filter];
      return { filter, label: count === undefined ? label : `${label} (${count})` };
    });
  });

  // Lương đứng trên việc khoán, chỉ ở trang đầu
  private readonly salaries = computed(() =>
    this.wages.hasValue() && this.query().page === 1 ? this.wages.value().salaries : null,
  );
  protected readonly monthSalaries = computed((): MonthSalary[] => {
    const { filter } = this.query();
    return filter === 'due' || filter === 'paid' ? (this.salaries()?.[filter] ?? []) : [];
  });
  protected readonly unrated = computed(() =>
    this.query().filter === 'unpriced' ? (this.salaries()?.unrated ?? []) : [],
  );
  protected readonly isEmpty = computed(
    () =>
      this.orders.value().items.length + this.monthSalaries().length + this.unrated().length === 0,
  );

  protected readonly isBusy = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);
  // Việc đang hỏi phân thuốc đã dùng trước khi báo xong
  protected readonly finishing = signal<{ id: string; question: FinishQuestion } | undefined>(
    undefined,
  );

  protected filterBy(filter: Filter): void {
    this.finishing.set(undefined);
    this.query.set({ page: 1, filter });
  }

  protected goToPage(page: number): void {
    this.finishing.set(undefined);
    this.query.update((query) => ({ ...query, page }));
  }

  protected changeStatus(id: string, input: StatusInput): Promise<void> {
    return this.run(async () => {
      // Người cuối của việc có phân thuốc thì phải nhập lượng đã dùng trước
      if (input.status === 'done' && !input.suppliesUsed) {
        const question = await this.workOrdersService.askFinish(id);
        if (question.supplies) {
          this.finishing.set({ id, question });
          return;
        }
      }
      await this.workOrdersService.changeStatus(id, input);
      this.finishing.set(undefined);
    });
  }

  protected paySalary(staffId: string, input: PayInput): Promise<void> {
    return this.run(() => this.salariesService.pay(staffId, input));
  }

  protected cancelSalary({ staffId, month }: MonthSalary): Promise<void> {
    return this.run(() => this.salariesService.cancelPayment(staffId, month));
  }

  private async run(action: () => Promise<void>): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.actionError.set(undefined);
    try {
      // Bước 2: Lưu
      await action();
    } catch (error) {
      this.actionError.set(apiErrorMessage(error));
    } finally {
      // Bước 3: Tải lại dù thành công hay lỗi, vì người khác có thể vừa đổi việc này
      this.isBusy.set(false);
      this.orders.reload();
      this.wages.reload();
    }
  }
}
