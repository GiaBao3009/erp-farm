import { Component, input } from '@angular/core';

import { SourceLink } from '~/shared/pest-library/library.type';

// Danh sách tài liệu gốc, chữ nhỏ, mở ở thẻ mới
@Component({
  selector: 'app-source-links',
  styleUrl: './source-links.scss',
  templateUrl: './source-links.html',
})
export class SourceLinks {
  readonly sources = input.required<readonly SourceLink[]>();
}
