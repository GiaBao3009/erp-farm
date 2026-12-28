import { Component, computed, input, linkedSignal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { HillPipe } from '~/shared/hill-pipe';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { shortDate } from '~/shared/vn-time';

import { Job, JobDue } from '../../dashboard.type';

type Tab = 'all' | JobDue;

const TABS: readonly Tab[] = ['all', 'late', 'today', 'upcoming'];
const BADGES: Record<JobDue, string> = {
  late: 'badge--danger',
  today: '',
  upcoming: 'badge--success',
};
// Số việc hiện sẵn, nhiều hơn thì bấm xem cả
const SHOWN = 5;

const text = VI.overview.jobs;

// Việc chưa xong, lọc theo hạn
@Component({
  imports: [HillPipe, Icon, RouterLink],
  selector: 'app-dashboard-job-list',
  styleUrl: './job-list.scss',
  templateUrl: './job-list.html',
})
export class JobList {
  readonly jobs = input.required<Job[]>();
  // "cả vườn" hoặc tên đồi. Đổi đồi thì quay về mục Tất cả
  readonly place = input.required<string>();

  protected readonly text = text;
  protected readonly tab = linkedSignal<string, Tab>({
    source: this.place,
    computation: () => 'all',
  });
  protected readonly isExpanded = linkedSignal({
    source: this.tab,
    computation: () => false,
  });

  protected readonly tabs = computed(() =>
    TABS.map((tab) => ({ tab, label: text.tabs[tab], count: this.jobsOf(tab).length })),
  );
  protected readonly filtered = computed(() => this.jobsOf(this.tab()));
  protected readonly hasMore = computed(() => this.filtered().length > SHOWN);
  protected readonly rows = computed(() => {
    const jobs = this.isExpanded() ? this.filtered() : this.filtered().slice(0, SHOWN);
    return jobs.map((job) => ({
      ...job,
      badge: BADGES[job.due],
      dueText: dueText(job),
      dateText: shortDate(job.endDate),
      workers: job.workerNames.join(', '),
    }));
  });

  private jobsOf(tab: Tab): Job[] {
    return tab === 'all' ? this.jobs() : this.jobs().filter((job) => job.due === tab);
  }
}

function dueText({ due, days }: Job): string {
  if (due === 'today') return text.today;
  return `${due === 'late' ? text.lateBy : text.left} ${days} ${text.days}`;
}
