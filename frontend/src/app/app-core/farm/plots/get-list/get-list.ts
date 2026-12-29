import { Component, computed, DestroyRef, inject, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { treeAgeText } from '~/shared/tree-age';

import { HillToday } from '../module/hill-today/hill-today';
import { PlotsService } from '../plots.service';

const RELOAD_EVERY = 60_000;

@Component({
  imports: [EmptyState, HillToday, Icon, QuantityPipe, RouterLink],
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
  protected readonly ageText = treeAgeText;
  protected readonly guideTitle = VI.guides.title;
  private readonly plotsService = inject(PlotsService);
  protected readonly hills = this.plotsService.getHills();
  protected readonly today = this.plotsService.getToday();
  protected readonly shownHills = computed(() => {
    if (!this.hills.hasValue()) return [];
    const hill = this.hills.value().filter(({ id }) => id === this.hillId());
    return hill.length > 0 ? hill : this.hills.value();
  });
  protected readonly canCreate = computed(() => this.auth.can('farm.plots', 'create'));
  protected readonly canUpdate = computed(() => this.auth.can('farm.plots', 'update'));
  protected readonly canViewGuides = computed(() => this.auth.can('farm.guides', 'view'));
  protected readonly errorMessage = computed(() => {
    const error = this.hills.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  constructor() {
    // Mở lại app từ nền, hoặc để màn hình mở lâu: tải lại xem ai đang làm
    const reload = () => {
      if (document.visibilityState === 'visible') this.today.reload();
    };
    const timer = setInterval(reload, RELOAD_EVERY);
    document.addEventListener('visibilitychange', reload);
    inject(DestroyRef).onDestroy(() => {
      clearInterval(timer);
      document.removeEventListener('visibilitychange', reload);
    });
  }
}
