import { Component, computed, input } from '@angular/core';

import { VI } from '~/shared/i18n/vi';

import { Hill, PlotsToday } from '../../plots.type';
import { hillToday, JOB_BADGES } from '../../plots.view';

// Tóm tắt một đồi hôm nay: việc gì, ai làm, tới đâu
@Component({
  selector: 'app-plots-hill-today',
  styleUrl: './hill-today.scss',
  templateUrl: './hill-today.html',
})
export class HillToday {
  readonly hill = input.required<Hill>();
  readonly today = input.required<PlotsToday>();

  protected readonly text = VI.farm;
  protected readonly badges = JOB_BADGES;
  protected readonly states = { ...VI.attendance.state, late: VI.farm.late };
  protected readonly jobs = computed(() => hillToday(this.hill(), this.today()));
}
