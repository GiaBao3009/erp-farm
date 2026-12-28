import { Component, computed, input } from '@angular/core';

import { VI } from '~/shared/i18n/vi';

import { Hill, PlotsToday } from '../../plots.type';
import { hillToday } from '../../plots.view';

// Tóm tắt một đồi hôm nay: ai đang làm gì
@Component({
  selector: 'app-plots-hill-today',
  styleUrl: './hill-today.scss',
  templateUrl: './hill-today.html',
})
export class HillToday {
  readonly hill = input.required<Hill>();
  readonly today = input.required<PlotsToday>();

  protected readonly text = VI.farm;
  protected readonly states = VI.attendance.state;
  protected readonly jobs = computed(() => hillToday(this.hill(), this.today()));
}
