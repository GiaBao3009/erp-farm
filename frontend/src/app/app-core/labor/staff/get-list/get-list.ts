import { Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { StaffDays } from '~/shared/staff-days/staff-days';

// Trang riêng cho người chỉ có quyền Nhân sự. Người có quyền Chấm công thì xem ở trang Chấm công
@Component({
  imports: [Icon, RouterLink, StaffDays],
  selector: 'app-staff-get-list',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);

  protected readonly text = VI.staff;
  protected readonly canCreate = computed(() => this.auth.can('labor.staff', 'create'));
}
