import { Component, computed, DestroyRef, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { dayState } from '~/shared/day-state';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { StatCard, StatCards } from '~/shared/stat-cards/stat-cards';
import { longDate } from '~/shared/vn-time';
import { WeatherCard } from '~/shared/weather/weather-card/weather-card';
import { WeatherService } from '~/shared/weather/weather.service';

import { DashboardService } from '../dashboard.service';
import { groupJobs, hillViews, isAtHill, listNotices } from '../dashboard.view';
import { FarmMap } from '../module/farm-map/farm-map';
import { JobList } from '../module/job-list/job-list';
import { LowSupplies } from '../module/low-supplies/low-supplies';
import { PayrollLinks } from '../module/payroll-links/payroll-links';
import { PeopleDonut } from '../module/people-donut/people-donut';
import { TopMenu } from '../module/top-menu/top-menu';
import { PhoneSummary } from '../module/phone-summary/phone-summary';

@Component({
  imports: [
    FarmMap,
    Icon,
    JobList,
    LowSupplies,
    PayrollLinks,
    PeopleDonut,
    PhoneSummary,
    RouterLink,
    StatCards,
    TopMenu,
    WeatherCard,
  ],
  selector: 'app-dashboard-main',
  styleUrl: './main.scss',
  templateUrl: './main.html',
})
export class Main {
  private readonly auth = inject(AuthService);

  protected readonly text = VI.overview;
  protected readonly weatherText = VI.weather;
  protected readonly common = VI.common;
  protected readonly canAssign = computed(() => this.auth.can('labor.attendance', 'create'));
  protected readonly canOpenHill = computed(() => this.auth.can('farm.plots', 'view'));

  protected readonly canOpenWeather = computed(() => this.auth.can('weather.forecast', 'view'));

  protected readonly dashboard = inject(DashboardService).getDashboard();
  protected readonly forecast = inject(WeatherService).getForecast();
  // Đọc value() lúc đang lỗi thì Angular ném lỗi, nên phải hỏi hasValue() trước
  protected readonly data = computed(() =>
    this.dashboard.hasValue() ? this.dashboard.value() : undefined,
  );
  protected readonly weather = computed(() =>
    this.forecast.hasValue() ? this.forecast.value() : undefined,
  );
  protected readonly errorMessage = computed(() => errorText(this.dashboard.error()));
  protected readonly weatherError = computed(() => errorText(this.forecast.error()));
  protected readonly dateText = computed(() => {
    const data = this.data();
    return data ? longDate(data.date) : '';
  });

  private readonly allItems = computed(() => this.data()?.labor?.today ?? []);
  protected readonly allJobs = computed(() => groupJobs(this.allItems(), this.data()?.date ?? ''));
  protected readonly hills = computed(() => hillViews(this.data()?.hills ?? [], this.allJobs()));

  protected readonly notices = computed(() => listNotices(this.data(), this.allJobs()));

  // Đồi đang chọn trên bản đồ, trống là cả vườn
  protected readonly selectedId = signal<string | undefined>(undefined);
  private readonly selectedHill = computed(
    () => this.hills().find((hill) => hill.id === this.selectedId())?.name,
  );
  protected readonly place = computed(() => this.selectedHill() ?? this.text.wholeFarm);
  protected readonly items = computed(() => this.ofSelectedHill(this.allItems()));
  protected readonly jobs = computed(() => this.ofSelectedHill(this.allJobs()));

  // Thẻ số luôn tính cho cả vườn
  protected readonly cards = computed((): StatCard[] => {
    const text = this.text.stats;
    const hills = this.hills();
    const forest = hills.filter((hill) => hill.status === 'forest').length;
    const hillCard: StatCard = {
      label: text.hills,
      value: hills.length - forest,
      total: hills.length,
      note: forest > 0 ? `${forest} ${text.hillsNote}` : text.hillsAll,
      icon: 'farm',
      tone: 'success',
    };
    if (!this.data()?.labor) return [hillCard];

    const items = this.allItems();
    const working = items.filter((item) => dayState(item) === 'working').length;
    const count = (due: string) => this.allJobs().filter((job) => job.due === due).length;
    return [
      hillCard,
      {
        label: text.people,
        value: items.length,
        note: `${working} ${text.peopleNote}`,
        icon: 'people',
        tone: 'info',
      },
      {
        label: text.late,
        value: count('late'),
        note: text.lateNote,
        icon: 'late',
        tone: 'danger',
      },
      {
        label: text.today,
        value: count('today'),
        note: text.todayNote,
        icon: 'date',
        tone: 'warning',
      },
    ];
  });

  constructor() {
    // Mở lại app từ nền thì tải lại để thấy số mới
    const resume = () => {
      if (document.visibilityState !== 'visible') return;
      this.dashboard.reload();
      this.forecast.reload();
    };
    document.addEventListener('visibilitychange', resume);
    inject(DestroyRef).onDestroy(() => document.removeEventListener('visibilitychange', resume));
  }

  private ofSelectedHill<T extends { hillName: string | null }>(items: T[]): T[] {
    const name = this.selectedHill();
    if (name === undefined) return items;
    const isActive = this.hills().some((hill) => hill.name === name && hill.status !== 'forest');
    return items.filter((item) => isAtHill(item, name, isActive));
  }
}

function errorText(error: unknown): string | undefined {
  return error ? apiErrorMessage(error) : undefined;
}
