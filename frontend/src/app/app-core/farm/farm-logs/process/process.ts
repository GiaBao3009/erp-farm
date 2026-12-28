import { Component, computed, inject, signal } from '@angular/core';
import { apply, form, FormField, FormRoot, required, validate } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { apiErrorMessage } from '~/shared/api-error';
import { FARM_LOG_KINDS, FarmLogKind, usesPesticide } from '~/shared/farm-work';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { createRequestId } from '~/shared/request-id';
import { submission } from '~/shared/submission';
import {
  SuppliesForm,
  suppliesSchema,
  SuppliesUsedField,
  toSuppliesUsed,
} from '~/shared/supplies-used/supplies-used';
import { vnToday } from '~/shared/vn-time';

import { FarmLogsService } from '../farm-logs.service';

interface FarmLogForm {
  kind: FarmLogKind | '';
  plotId: string;
  used: SuppliesForm;
  doneOn: string;
  note: string;
}

// Ghi nhật ký canh tác
@Component({
  imports: [FieldError, FormField, FormRoot, RouterLink, SuppliesUsedField],
  selector: 'app-farm-logs-process',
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
  protected readonly usesPesticide = usesPesticide;
  protected readonly options = this.farmLogsService.getOptions();
  protected readonly plots = computed(() =>
    this.options.hasValue() ? this.options.value().plots : [],
  );
  protected readonly loadError = computed(() => {
    const error = this.options.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  protected readonly serverError = signal<string | undefined>(undefined);
  private readonly model = signal<FarmLogForm>({
    kind: '',
    plotId: '',
    used: { supplies: [], quarantineDays: null },
    doneOn: this.today,
    note: '',
  });
  protected readonly logForm = form(
    this.model,
    (path) => {
      required(path.kind, { message: VI.common.required });
      required(path.plotId, { message: VI.common.required });
      apply(path.used, suppliesSchema);
      required(path.doneOn, { message: VI.common.required });
      validate(path.doneOn, ({ value }) =>
        value() > this.today
          ? { kind: 'future', message: VI.warehouse.movement.dateInvalid }
          : undefined,
      );
    },
    submission(this.serverError, () => this.save()),
  );

  // Lần phun trước ở đồi đang chọn, để nhắc trùng nhóm thuốc
  protected readonly lastSpray = computed(() => {
    const plotId = this.logForm.plotId().value();
    return this.options.hasValue()
      ? this.options.value().lastSprays.find((spray) => spray.plotId === plotId)
      : undefined;
  });

  private async save(): Promise<void> {
    const value = this.logForm().value();
    // Form đã bắt chọn loại việc
    if (!value.kind) return;
    // Bước 1: Lưu. Máy chủ tự trừ kho, thiếu hàng thì không ghi gì cả
    const { used, kind, ...rest } = value;
    await this.farmLogsService.create({
      ...rest,
      ...toSuppliesUsed(used, usesPesticide(kind)),
      kind,
      requestId: this.requestId,
    });
    // Bước 2: Về danh sách
    await this.router.navigateByUrl('/farm/farm-logs/get-list');
  }
}
