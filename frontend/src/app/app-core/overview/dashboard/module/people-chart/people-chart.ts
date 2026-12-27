import { Component, computed, input, signal } from '@angular/core';

import { VI } from '~/shared/i18n/vi';
import { shortDate, shortDay } from '~/shared/vn-time';

import { DailyCount } from '../../dashboard.type';

const text = VI.overview.chart;
const HEIGHT = 150;
const LINES = 3;

// Đường số người đã vào làm từng ngày. Rê chuột hoặc chạm một ngày thì hiện số của ngày đó
@Component({
  selector: 'app-dashboard-people-chart',
  styleUrl: './people-chart.scss',
  templateUrl: './people-chart.html',
})
export class PeopleChart {
  readonly days = input.required<DailyCount[]>();

  protected readonly text = text;
  protected readonly hovered = signal<number | undefined>(undefined);

  // Trục chia 3 khoảng bằng nhau, luôn là số chẵn người
  private readonly step = computed(() => {
    const max = Math.max(...this.days().map((day) => day.workerCount));
    return Math.max(1, Math.ceil(max / LINES));
  });
  protected readonly lines = computed(() =>
    Array.from({ length: LINES + 1 }, (_, index) => ({
      value: index * this.step(),
      bottom: (index / LINES) * 100,
    })),
  );
  protected readonly points = computed(() => {
    const days = this.days();
    const top = this.step() * LINES;
    return days.map((day, index) => ({
      ...day,
      label: `${shortDay(day.date)}: ${day.workerCount} ${text.unit}`,
      dateText: shortDate(day.date),
      x: ((index + 0.5) / days.length) * 100,
      y: (day.workerCount / top) * 100,
    }));
  });
  protected readonly line = computed(() =>
    this.points()
      .map(({ x, y }) => `${x},${HEIGHT - (y / 100) * HEIGHT}`)
      .join(' '),
  );
  // Không chỉ vào ngày nào thì hiện ngày mới nhất
  protected readonly shown = computed(() => {
    const points = this.points();
    return points[this.hovered() ?? points.length - 1];
  });
  // Đọc cho người dùng trình đọc màn hình
  protected readonly summary = computed(() =>
    this.points()
      .map((point) => point.label)
      .join(', '),
  );
}
