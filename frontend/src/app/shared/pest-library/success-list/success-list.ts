import { DatePipe } from '@angular/common';
import { Component, computed, input } from '@angular/core';

import { VI } from '~/shared/i18n/vi';
import { jpegUrl } from '~/shared/shrink-photo';
import { VN_TIMEZONE } from '~/shared/vn-time';

import { PestSuccess, Treatment } from '../library.type';

// Những lần vườn đã xử lý mà khỏi hoặc có đỡ
@Component({
  imports: [DatePipe],
  selector: 'app-success-list',
  styleUrl: './success-list.scss',
  templateUrl: './success-list.html',
})
export class SuccessList {
  readonly successes = input.required<readonly PestSuccess[]>();

  protected readonly text = VI.treatment;
  protected readonly timezone = VN_TIMEZONE;
  protected readonly rows = computed(() =>
    this.successes().map((success) => ({
      ...success,
      photoUrl: jpegUrl(success.thumbnail),
      place: success.hillName ?? VI.pests.noPlot,
      result: VI.treatment.outcomes[success.treatment.outcome].toLowerCase(),
      done: stepsText(success.treatment),
      medicine: medicineText(success.treatment),
    })),
  );
}

// "Cắt cành bệnh. Tỉa tán cho thoáng."
export function stepsText({ steps, note }: Treatment): string {
  return [...steps, note]
    .filter(Boolean)
    .map((step) => step.replace(/\.+$/, ''))
    .join('. ')
    .concat('.');
}

export function medicineText({ group }: Treatment): string {
  const { groups, medicineGroup } = VI.treatment;
  if (group === 'none') return groups.none;
  return `${medicineGroup}: ${group === 'other' ? groups.other.toLowerCase() : group}`;
}
