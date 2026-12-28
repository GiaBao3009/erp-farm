import { Component, computed, input, model } from '@angular/core';

import { VI } from '../i18n/vi';
import { Icon } from '../icon/icon';
import { movePeriod, periodLabel, periodOf, PeriodUnit } from '../period';
import { vnToday } from '../vn-time';

// Chọn kỳ để xem: ngày, tháng, năm, rồi lùi hoặc tới. Không đi quá kỳ hiện tại
@Component({
  imports: [Icon],
  selector: 'app-period-picker',
  styleUrl: './period-picker.scss',
  templateUrl: './period-picker.html',
})
export class PeriodPicker {
  // Chỉ có 1 loại thì không hiện nút chọn loại
  readonly units = input<readonly PeriodUnit[]>(['day', 'month', 'year']);
  readonly unit = model.required<PeriodUnit>();
  // Một ngày bất kỳ trong kỳ đang xem
  readonly date = model.required<string>();

  protected readonly text = VI.period;
  protected readonly today = vnToday();
  protected readonly label = computed(() => periodLabel(this.unit(), this.date()));
  protected readonly isLatest = computed(() => periodOf(this.unit(), this.date()).to >= this.today);

  // Đổi loại thì về kỳ có hôm nay
  protected choose(unit: PeriodUnit): void {
    this.unit.set(unit);
    this.date.set(this.today);
  }

  protected move(step: 1 | -1): void {
    this.date.set(movePeriod(this.unit(), this.date(), step));
  }

  // Ô ngày bị xóa trống thì giữ ngày cũ
  protected pick(date: string): void {
    if (date && date <= this.today) this.date.set(date);
  }
}
