import { Component } from '@angular/core';
import { RouterLink, RouterLinkActive } from '@angular/router';

import { VI } from '~/shared/i18n/vi';

// Tiêu đề Thư viện và 3 phần: Sâu bệnh, Phòng bệnh, Chăm sóc
@Component({
  imports: [RouterLink, RouterLinkActive],
  selector: 'app-library-head',
  styleUrl: './library-head.scss',
  templateUrl: './library-head.html',
})
export class LibraryHead {
  protected readonly text = VI.library;
}
