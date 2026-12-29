import { Component, computed, input, linkedSignal, output } from '@angular/core';
import { form, FormField, FormRoot, maxLength, required } from '@angular/forms/signals';

import { FARM_LOG_KINDS, FarmLogKind } from '~/shared/farm-work';
import { FieldError } from '~/shared/field-error/field-error';
import { ALL_HILLS, HillPipe, toPlotId } from '~/shared/hill-pipe';
import { VI } from '~/shared/i18n/vi';

import { PlotOption, StaffDay, WorkInput } from '../../staff.type';

// Trong ngày đang chọn, nhân sự ở đồi nào, làm gì. Đi nhiều đồi thì thêm nhiều dòng
@Component({
  imports: [FieldError, FormField, FormRoot, HillPipe],
  selector: 'app-staff-day-works',
  styleUrl: './day-works.scss',
  templateUrl: './day-works.html',
})
export class DayWorks {
  readonly day = input.required<StaffDay>();
  readonly personName = input.required<string>();
  readonly plots = input.required<PlotOption[]>();
  readonly canUpdate = input.required<boolean>();
  readonly isBusy = input.required<boolean>();
  readonly added = output<WorkInput>();
  readonly removed = output<string>();

  protected readonly text = VI.staff;
  protected readonly common = VI.common;
  protected readonly allHills = ALL_HILLS;
  protected readonly kinds = FARM_LOG_KINDS;
  protected readonly kindNames = VI.farmLogs.kinds;

  // Đổi ngày hoặc lưu xong một dòng thì form trống lại. Lưu lỗi thì giữ nguyên
  private readonly formKey = computed(() => `${this.day().date}:${this.day().works.length}`);
  protected readonly workForm = form(
    linkedSignal<string, { plotId: string; kind: FarmLogKind | ''; note: string }>({
      source: this.formKey,
      computation: () => ({ plotId: '', kind: '', note: '' }),
    }),
    (path) => {
      required(path.plotId, { message: VI.common.required });
      required(path.kind, { message: VI.common.required });
      maxLength(path.note, 200, { message: VI.staff.workNoteTooLong });
    },
    { submission: { action: async () => this.add() } },
  );

  private add(): void {
    const { plotId, kind, note } = this.workForm().value();
    if (!kind) return;
    this.added.emit({ date: this.day().date, plotId: toPlotId(plotId), kind, note });
    this.workForm().reset();
  }
}
