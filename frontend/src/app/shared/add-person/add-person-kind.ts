import { Component, computed, inject } from '@angular/core';
import { RouterLink, RouterLinkActive } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { VI } from '~/shared/i18n/vi';

// Thêm người: chọn thợ khoán hay người làm tháng. Chỉ hiện khi người dùng thêm được cả hai
@Component({
  imports: [RouterLink, RouterLinkActive],
  selector: 'app-add-person-kind',
  styleUrl: './add-person-kind.scss',
  templateUrl: './add-person-kind.html',
})
export class AddPersonKind {
  private readonly auth = inject(AuthService);

  protected readonly text = VI.addPerson;
  protected readonly canChoose = computed(
    () => this.auth.can('labor.attendance', 'create') && this.auth.can('labor.staff', 'create'),
  );
}
