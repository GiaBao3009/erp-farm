import { Component } from '@angular/core';

import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';

@Component({
  imports: [EmptyState],
  selector: 'app-dashboard-main',
  styleUrl: './main.scss',
  templateUrl: './main.html',
})
export class Main {
  protected readonly text = VI.overview;
}
