import { Component, input, linkedSignal, output, signal, untracked } from '@angular/core';
import { form, FormField, FormRoot, required, validate } from '@angular/forms/signals';

import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { vnTimeText, vnTimeToIso } from '~/shared/vn-time';

import { AttendanceEntry, TimeInput } from '../../attendance.type';

// Nhập giờ vào, giờ về bằng tay: sửa một lượt, hoặc ghi bù khi quên điểm danh
@Component({
  imports: [FieldError, FormField, FormRoot],
  selector: 'app-attendance-time-form',
  templateUrl: './time-form.html',
})
export class TimeForm {
  readonly date = input.required<string>();
  // Trống là ghi bù lượt mới
  readonly entry = input<AttendanceEntry>();
  readonly canDelete = input.required<boolean>();
  readonly isBusy = input.required<boolean>();
  readonly error = input<string>();
  readonly saved = output<TimeInput>();
  readonly deleted = output<void>();
  readonly closed = output<void>();

  protected readonly text = VI.attendance;
  protected readonly common = VI.common;
  protected readonly isConfirmingDelete = signal(false);

  // Chỉ điền lại khi mở lượt khác, để danh sách tải lại không xóa số đang gõ
  protected readonly timeForm = form(
    linkedSignal({
      source: () => this.entry()?.id,
      computation: () => {
        const entry = untracked(this.entry);
        return {
          checkIn: entry ? vnTimeText(entry.checkInAt) : '',
          checkOut: entry?.checkOutAt ? vnTimeText(entry.checkOutAt) : '',
        };
      },
    }),
    (path) => {
      required(path.checkIn, { message: VI.common.required });
      validate(path.checkOut, ({ value, valueOf }) =>
        value() && value() < valueOf(path.checkIn)
          ? { kind: 'checkOut', message: VI.attendance.checkOutInvalid }
          : undefined,
      );
    },
    { submission: { action: async () => this.saved.emit(this.toInput()) } },
  );

  // Ô giờ không có giây: giờ nào không đổi thì giữ nguyên giờ gốc
  private toInput(): TimeInput {
    const { checkIn, checkOut } = this.timeForm().value();
    const entry = this.entry();
    const keepOrParse = (text: string, original: string | null | undefined) =>
      original && vnTimeText(original) === text ? original : vnTimeToIso(this.date(), text);
    return {
      checkInAt: keepOrParse(checkIn, entry?.checkInAt),
      checkOutAt: checkOut ? keepOrParse(checkOut, entry?.checkOutAt) : null,
    };
  }
}
