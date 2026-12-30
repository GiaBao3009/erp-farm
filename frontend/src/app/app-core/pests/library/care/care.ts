import { Component, computed, inject, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { VI } from '~/shared/i18n/vi';

import { CARE_YEARS, CURRENT_YEAR } from '../care.data';
import { AdviceCard } from '../module/advice-card/advice-card';
import { LibraryHead } from '../module/library-head/library-head';
import { SourceLinks } from '../module/source-links/source-links';

// Chăm sóc theo từng năm, mở sẵn năm vườn đang ở
@Component({
  imports: [AdviceCard, LibraryHead, RouterLink, SourceLinks],
  selector: 'app-library-care',
  styleUrl: './care.scss',
  templateUrl: './care.html',
})
export class Care {
  readonly year = input<string>();

  private readonly auth = inject(AuthService);

  protected readonly text = VI.library;
  protected readonly years = CARE_YEARS;
  protected readonly canOpenGuides = computed(() => this.auth.can('farm.guides', 'view'));
  protected readonly care = computed(
    () =>
      CARE_YEARS.find(({ year }) => year === this.year()) ??
      CARE_YEARS.find(({ year }) => year === CURRENT_YEAR)!,
  );
  protected readonly isCurrent = computed(() => this.care().year === CURRENT_YEAR);
}
