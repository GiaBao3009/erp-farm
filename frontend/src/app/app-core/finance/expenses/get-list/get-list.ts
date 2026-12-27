import { Component } from '@angular/core';

import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';

@Component({
  imports: [EmptyState],
  selector: 'app-expenses-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  protected readonly text = VI.finance;
}
