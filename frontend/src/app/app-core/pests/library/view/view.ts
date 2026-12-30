import { Component, computed, inject, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { successesOf } from '~/shared/pest-library/find-entry';
import { LIBRARY } from '~/shared/pest-library/library.data';
import { LibraryEntry } from '~/shared/pest-library/library.type';
import { HANDBOOK, PEST_PROCESS_2021 } from '~/shared/pest-library/sources';
import { SuccessList } from '~/shared/pest-library/success-list/success-list';

import { LibraryService } from '../library.service';
import { SourceLinks } from '../module/source-links/source-links';

// Một bệnh: ảnh mẫu, dấu hiệu, cách phòng, cách chữa theo tài liệu, vườn mình đã làm gì
@Component({
  imports: [EmptyState, RouterLink, SourceLinks, SuccessList],
  selector: 'app-library-view',
  styleUrl: './view.scss',
  templateUrl: './view.html',
})
export class View {
  readonly id = input.required<string>();

  protected readonly text = VI.library;
  protected readonly treatmentText = VI.treatment;
  protected readonly sources = [HANDBOOK, PEST_PROCESS_2021];
  protected readonly successList = inject(LibraryService).getSuccesses();
  private readonly documented = computed(() => LIBRARY.find((entry) => entry.id === this.id()));
  // Bệnh tài liệu không có thì mã là tên bệnh vườn đã ghi
  protected readonly successes = computed(() =>
    this.successList.hasValue()
      ? successesOf(this.successList.value(), this.documented()?.name ?? this.id())
      : [],
  );
  protected readonly entry = computed<LibraryEntry | undefined>(() => {
    const first = this.successes()[0];
    return (
      this.documented() ??
      (first && {
        id: this.id(),
        name: first.disease,
        parts: [],
        photos: [],
        signs: first.sign ? [first.sign] : [],
        source: VI.library.ownSource,
        advice: VI.library.ownAdvice,
      })
    );
  });
  protected readonly isOwn = computed(() => !this.documented());
}
