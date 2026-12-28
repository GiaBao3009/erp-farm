import { DecimalPipe } from '@angular/common';
import { Component, computed, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { skyText } from '~/shared/weather/sky-text';
import { Forecast } from '~/shared/weather/weather.type';

import { HillView, Job, Suggestion } from '../../dashboard.type';

// Đầu trang Tổng quan trên điện thoại: thời tiết, 3 con số, mỗi đồi một dòng.
// Máy tính và máy tính bảng không hiện khối này.
@Component({
  imports: [DecimalPipe, Icon, QuantityPipe, RouterLink],
  selector: 'app-dashboard-phone-summary',
  styleUrl: './phone-summary.scss',
  templateUrl: './phone-summary.html',
})
export class PhoneSummary {
  readonly hills = input.required<HillView[]>();
  readonly jobs = input.required<Job[]>();
  readonly forecast = input.required<Forecast | null | undefined>();
  // null là không có quyền xem
  readonly peopleCount = input.required<number | null>();
  readonly lowSupplyCount = input.required<number | null>();
  // Quyền mở trang Thời tiết, Đồi canh tác
  readonly canOpenWeather = input.required<boolean>();
  readonly canOpenHill = input.required<boolean>();

  readonly suggestions = input.required<Suggestion[]>();
  readonly canAssign = input.required<boolean>();

  protected readonly text = VI.overview.phone;
  protected readonly sky = computed(() => {
    const forecast = this.forecast();
    return forecast ? skyText(forecast.now.symbol) : '';
  });
  protected readonly lateCount = computed(
    () => this.jobs().filter((job) => job.due === 'late').length,
  );

  // Việc gấp nhất đứng đầu, vì danh sách việc đã xếp theo hạn
  protected readonly rows = computed(() =>
    this.hills().map((hill) => {
      const jobs = this.jobs().filter((job) => job.hillName === hill.name);
      return { ...hill, note: jobNote(jobs), statusText: VI.overview.map.status[hill.status] };
    }),
  );
}

// "Cắt cỏ: Tuấn, An và 1 việc khác"
function jobNote([first, ...others]: Job[]): string {
  if (!first) return '';
  const note = `${first.taskName}: ${first.workerNames.join(', ')}`;
  const more = VI.overview.phone.moreJobs.replace('{count}', String(others.length));
  return others.length > 0 ? `${note} ${more}` : note;
}
