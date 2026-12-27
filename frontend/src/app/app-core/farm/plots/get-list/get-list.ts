import { Component, computed, inject, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { QuantityPipe } from '~/shared/quantity-pipe';

import { PlotsService } from '../plots.service';

@Component({
  imports: [EmptyState, Icon, QuantityPipe, RouterLink],
  selector: 'app-plots-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);

  // Mở từ bản đồ vườn thì chỉ xem đồi đã bấm: ?hillId=...
  readonly hillId = input<string>();

  protected readonly text = VI.farm;
  protected readonly common = VI.common;
  protected readonly hills = inject(PlotsService).getHills();
  protected readonly shownHills = computed(() => {
    if (!this.hills.hasValue()) return [];
    const hill = this.hills.value().filter(({ id }) => id === this.hillId());
    return hill.length > 0 ? hill : this.hills.value();
  });
  protected readonly canCreate = computed(() => this.auth.can('farm.plots', 'create'));
  protected readonly canUpdate = computed(() => this.auth.can('farm.plots', 'update'));
  protected readonly errorMessage = computed(() => {
    const error = this.hills.error();
    return error ? apiErrorMessage(error) : undefined;
  });
}
