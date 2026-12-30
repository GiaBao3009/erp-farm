import { Component, computed, inject, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';
import { findEntry, isSameDisease, successesOf } from '~/shared/pest-library/find-entry';
import { LIBRARY, LIBRARY_PARTS } from '~/shared/pest-library/library.data';
import { jpegUrl } from '~/shared/shrink-photo';

import { LibraryService } from '../library.service';
import { LibraryHead } from '../module/library-head/library-head';

// ?part=own: những bệnh vườn đã xử lý có kết quả
const OWN_PART = 'own';
const PART_LABELS = new Map(LIBRARY_PARTS.map((item) => [item.part, item.label]));

// Ảnh mẫu sâu bệnh sầu riêng, lọc theo chỗ bị bệnh. Bộ lọc nằm trên địa chỉ để bấm quay lại không mất
@Component({
  imports: [LibraryHead, RouterLink],
  selector: 'app-library-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  readonly part = input<string>();

  protected readonly text = VI.library;
  protected readonly parts = LIBRARY_PARTS;
  protected readonly treatmentText = VI.treatment;
  protected readonly ownPart = OWN_PART;
  protected readonly successes = inject(LibraryService).getSuccesses();
  // Mục có trong tài liệu, rồi tới bệnh chỉ có ghi chép của vườn
  private readonly entries = computed(() => {
    const successes = this.successes.hasValue() ? this.successes.value() : [];
    const documented = LIBRARY.map((entry) => ({
      id: entry.id,
      name: entry.name,
      photoUrl: entry.photos[0]?.url,
      parts: entry.parts,
      ownCount: successesOf(successes, entry.name).length,
    }));
    const own = successes
      .filter(
        ({ disease }, index) =>
          !findEntry(disease) &&
          index === successes.findIndex((other) => isSameDisease(other.disease, disease)),
      )
      .map(({ disease, thumbnail }) => ({
        id: disease,
        name: disease,
        photoUrl: jpegUrl(thumbnail),
        parts: [],
        ownCount: successesOf(successes, disease).length,
      }));
    return [...documented, ...own];
  });
  protected readonly items = computed(() => {
    const chosen = this.part();
    const isOwn = chosen === OWN_PART;
    return this.entries()
      .filter(
        ({ ownCount, parts }) =>
          !chosen || (isOwn ? ownCount > 0 : parts.some((part) => part === chosen)),
      )
      .map(({ ownCount, parts, ...entry }) => ({
        ...entry,
        note:
          isOwn || parts.length === 0
            ? `${VI.library.doneBefore} ${ownCount} ${VI.library.times}`
            : parts.map((part) => PART_LABELS.get(part)).join('; '),
      }));
  });
}
