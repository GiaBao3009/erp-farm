import { DatePipe } from '@angular/common';
import { Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { DueBadge } from '~/shared/due-badge/due-badge';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { VndPipe } from '~/shared/vnd-pipe';

import { PayablesService } from '../payables.service';

// Các khoản vườn còn phải trả: tiền đất, vật tư mua chịu. Số còn lại do BE tính
@Component({
  imports: [DatePipe, DueBadge, EmptyState, Icon, RouterLink, VndPipe],
  selector: 'app-payables-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);

  protected readonly text = VI.payables;
  protected readonly common = VI.common;
  protected readonly canCreate = computed(() => this.auth.can('capital.payables', 'create'));
  protected readonly canUpdate = computed(() => this.auth.can('capital.payables', 'update'));
  protected readonly payables = inject(PayablesService).getPayables();
  protected readonly items = computed(() =>
    (this.payables.hasValue() ? this.payables.value().items : []).map((payable) => ({
      ...payable,
      isPaid: Number(payable.left) === 0,
      hasPaid: Number(payable.paid) > 0,
    })),
  );
  protected readonly errorMessage = computed(() => {
    const error = this.payables.error();
    return error ? apiErrorMessage(error) : undefined;
  });
}
