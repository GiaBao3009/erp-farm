import { Component, computed, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';

import { LIBRARY, LIBRARY_SOURCES } from '../library.data';

// Một bệnh: ảnh mẫu, dấu hiệu, cách chữa theo tài liệu
@Component({
  imports: [EmptyState, RouterLink],
  selector: 'app-library-view',
  styleUrl: './view.scss',
  templateUrl: './view.html',
})
export class View {
  readonly id = input.required<string>();

  protected readonly text = VI.library;
  protected readonly sources = LIBRARY_SOURCES;
  protected readonly entry = computed(() => LIBRARY.find((entry) => entry.id === this.id()));
}
