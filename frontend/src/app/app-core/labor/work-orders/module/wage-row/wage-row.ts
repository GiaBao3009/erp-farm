import { Component, input } from '@angular/core';

import { InitialPipe } from '~/shared/initial-pipe';
import { VndPipe } from '~/shared/vnd-pipe';

// Khung một dòng tiền công: người, việc, hạn, số tiền, nút. Nút do nơi dùng đặt vào
@Component({
  imports: [InitialPipe, VndPipe],
  selector: 'app-work-orders-wage-row',
  styleUrl: './wage-row.scss',
  templateUrl: './wage-row.html',
})
export class WageRow {
  readonly name = input.required<string>();
  readonly tag = input.required<string>();
  readonly badge = input.required<string>();
  readonly work = input.required<string>();
  readonly term = input.required<string>();
  // "Trễ 2 ngày", trống là đúng hạn
  readonly late = input<string>();
  // Dòng nhỏ thêm: cách tính, đã đưa bao nhiêu
  readonly note = input<string>();
  readonly amount = input<string | null>();
}
