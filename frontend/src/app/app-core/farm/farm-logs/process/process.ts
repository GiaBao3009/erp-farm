import { Component, computed, inject, signal } from '@angular/core';
import {
  applyEach,
  form,
  FormField,
  FormRoot,
  hidden,
  max,
  min,
  pattern,
  required,
  validate,
} from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { apiErrorMessage } from '~/shared/api-error';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { DECIMAL_PATTERN, parseDecimal } from '~/shared/number-input';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { createRequestId } from '~/shared/request-id';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';

import { FarmLogsService } from '../farm-logs.service';
import { FARM_LOG_KINDS, FarmLogKind } from '../farm-logs.type';

interface FarmLogForm {
  kind: FarmLogKind | '';
  plotId: string;
  supplies: { supplyId: string; quantity: string }[];
  doneOn: string;
  quarantineDays: number | null;
  note: string;
}

// Việc có dùng thuốc nên hỏi số ngày cách ly
function usesPesticide(kind: string): boolean {
  return kind === 'spraying' || kind === 'flower_treatment';
}

// Ghi nhật ký canh tác
@Component({
  imports: [FieldError, FormField, FormRoot, QuantityPipe, RouterLink],
  selector: 'app-farm-logs-process',
  styleUrl: './process.scss',
  templateUrl: './process.html',
})
export class Process {
  private readonly router = inject(Router);
  private readonly farmLogsService = inject(FarmLogsService);
  // Gửi lại sau khi mất sóng thì dùng cùng mã, máy chủ không trừ kho lần nữa
  private readonly requestId = createRequestId();

  protected readonly text = VI.farmLogs;
  protected readonly common = VI.common;
  protected readonly today = vnToday();
  protected readonly kinds = FARM_LOG_KINDS;
  protected readonly options = this.farmLogsService.getOptions();
  protected readonly plots = computed(() =>
    this.options.hasValue() ? this.options.value().plots : [],
  );
  // Vật tư còn hàng trong kho. Nông cụ, máy dùng xong vẫn còn nên không trừ ở đây
  protected readonly supplies = computed(() => {
    const supplies = this.options.hasValue() ? this.options.value().supplies : [];
    return supplies.filter(({ category, quantity }) => category !== 'tool' && Number(quantity) > 0);
  });
  protected readonly loadError = computed(() => {
    const error = this.options.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  protected readonly serverError = signal<string | undefined>(undefined);
  private readonly model = signal<FarmLogForm>({
    kind: '',
    plotId: '',
    supplies: [],
    doneOn: this.today,
    quarantineDays: null,
    note: '',
  });
  protected readonly logForm = form(
    this.model,
    (path) => {
      required(path.kind, { message: VI.common.required });
      required(path.plotId, { message: VI.common.required });
      applyEach(path.supplies, (item) => {
        required(item.supplyId, { message: VI.common.required });
        validate(item.supplyId, ({ value, valueOf }) => {
          const same = valueOf(path.supplies).filter(({ supplyId }) => supplyId === value());
          return value() && same.length > 1
            ? { kind: 'duplicate', message: VI.farmLogs.duplicateSupply }
            : undefined;
        });
        required(item.quantity, { message: VI.common.required });
        pattern(item.quantity, DECIMAL_PATTERN, { message: VI.common.quantityInvalid });
      });
      hidden(path.quarantineDays, { when: ({ valueOf }) => !usesPesticide(valueOf(path.kind)) });
      min(path.quarantineDays, 1, { message: VI.farmLogs.quarantineInvalid });
      max(path.quarantineDays, 365, { message: VI.farmLogs.quarantineInvalid });
      required(path.doneOn, { message: VI.common.required });
      validate(path.doneOn, ({ value }) =>
        value() > this.today
          ? { kind: 'future', message: VI.warehouse.movement.dateInvalid }
          : undefined,
      );
    },
    submission(this.serverError, () => this.save()),
  );

  protected unitOf(supplyId: string): string {
    return this.supplies().find((supply) => supply.id === supplyId)?.unit ?? '';
  }

  protected addSupply(): void {
    this.model.update((value) => ({
      ...value,
      supplies: [...value.supplies, { supplyId: '', quantity: '' }],
    }));
  }

  protected removeSupply(index: number): void {
    this.model.update((value) => ({
      ...value,
      supplies: value.supplies.filter((_, position) => position !== index),
    }));
    this.fillQuarantineDays();
  }

  // Lấy số ngày lớn nhất trong các thuốc đã chọn. Người dùng tự sửa rồi thì giữ nguyên
  protected fillQuarantineDays(): void {
    if (this.logForm.quarantineDays().dirty()) return;
    const chosen = this.model().supplies.map(({ supplyId }) => supplyId);
    const days = this.supplies()
      .filter(({ id }) => chosen.includes(id))
      .map(({ quarantineDays }) => quarantineDays ?? 0);
    this.model.update((value) => ({ ...value, quarantineDays: Math.max(0, ...days) || null }));
  }

  private async save(): Promise<void> {
    const value = this.logForm().value();
    // Form đã bắt chọn loại việc
    if (!value.kind) return;
    // Bước 1: Lưu. Máy chủ tự trừ kho, thiếu hàng thì không ghi gì cả
    await this.farmLogsService.create({
      ...value,
      kind: value.kind,
      requestId: this.requestId,
      quarantineDays: usesPesticide(value.kind) ? value.quarantineDays : null,
      supplies: value.supplies.map((item) => ({
        ...item,
        quantity: parseDecimal(item.quantity),
      })),
    });
    // Bước 2: Về danh sách
    await this.router.navigateByUrl('/farm/farm-logs/get-list');
  }
}
