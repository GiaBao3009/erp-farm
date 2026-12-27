import { Component, computed, inject } from '@angular/core';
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

  protected readonly text = VI.farm;
  protected readonly common = VI.common;
  protected readonly hills = inject(PlotsService).getHills();
  protected readonly canCreate = computed(() => this.auth.can('farm.plots', 'create'));
  protected readonly canUpdate = computed(() => this.auth.can('farm.plots', 'update'));
  protected readonly errorMessage = computed(() => {
    const error = this.hills.error();
    return error ? apiErrorMessage(error) : undefined;
  });
}
