import { Component, computed, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';

import { LIBRARY, LIBRARY_PARTS } from '../library.data';

const PART_LABELS = new Map(LIBRARY_PARTS.map((item) => [item.part, item.label]));

// Ảnh mẫu sâu bệnh sầu riêng, lọc theo chỗ bị bệnh. Bộ lọc nằm trên địa chỉ để bấm quay lại không mất
@Component({
  imports: [RouterLink],
  selector: 'app-library-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  readonly part = input<string>();

  protected readonly text = VI.library;
  protected readonly parts = LIBRARY_PARTS;
  protected readonly items = computed(() =>
    LIBRARY.filter((entry) => !this.part() || entry.parts.some((part) => part === this.part())).map(
      (entry) => ({
        id: entry.id,
        name: entry.name,
        photoUrl: entry.photos[0]?.url,
        partNames: entry.parts.map((part) => PART_LABELS.get(part)).join('; '),
      }),
    ),
  );
}
