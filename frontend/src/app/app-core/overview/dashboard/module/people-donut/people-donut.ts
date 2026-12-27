import { Component, computed, input } from '@angular/core';

import { DAY_STATES, dayState } from '~/shared/day-state';
import { VI } from '~/shared/i18n/vi';

import { DayWork } from '../../dashboard.type';

// Khoảng hở giữa hai phần, tính theo phần trăm vòng tròn
const GAP = 0.8;

// Vòng tròn số người theo tình trạng trong ngày
@Component({
  selector: 'app-dashboard-people-donut',
  styleUrl: './people-donut.scss',
  templateUrl: './people-donut.html',
})
export class PeopleDonut {
  readonly items = input.required<DayWork[]>();
  // "cả vườn" hoặc tên đồi
  readonly place = input.required<string>();

  protected readonly text = VI.overview.people;
  protected readonly total = computed(() => this.items().length);
  protected readonly parts = computed(() => {
    const states = this.items().map((item) => dayState(item));
    let start = 0;
    return DAY_STATES.map((state) => {
      const count = states.filter((own) => own === state).length;
      const length = this.total() > 0 ? (count / this.total()) * 100 : 0;
      const part = {
        state,
        label: VI.attendance.state[state],
        count,
        // Một phần chiếm cả vòng thì không cần khoảng hở
        dash: `${Math.max(0, length === 100 ? 100 : length - GAP)} 100`,
        offset: -start,
      };
      start += length;
      return part;
    });
  });
}
