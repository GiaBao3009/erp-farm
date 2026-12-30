import { Component, computed, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';
import { findEntry, isSameDisease } from '~/shared/pest-library/find-entry';
import { PestSuccess } from '~/shared/pest-library/library.type';
import { isInStock, isRepeated } from '~/shared/pest-library/medicine';
import { SuccessList } from '~/shared/pest-library/success-list/success-list';

import { Diagnosis, MedicineHints } from '../../diagnoses.type';

// Cách xử lý một bệnh đã rõ, lấy từ Thư viện. Không có trong tài liệu thì nói rõ, không tự nghĩ ra
@Component({
  imports: [RouterLink, SuccessList],
  selector: 'app-cure-box',
  styleUrl: './cure-box.scss',
  templateUrl: './cure-box.html',
})
export class CureBox {
  readonly diagnosis = input.required<Diagnosis>();
  readonly hints = input.required<MedicineHints>();
  // Những lần khác vườn đã xử lý bệnh này
  readonly successes = input.required<readonly PestSuccess[]>();
  readonly canAssign = input.required<boolean>();

  protected readonly text = VI.treatment;
  protected readonly libraryText = VI.library;
  protected readonly entry = computed(() => findEntry(this.diagnosis().disease));
  protected readonly groups = computed(() =>
    (this.entry()?.cure?.groups ?? []).map((name) => {
      const { inStock, lastGroups } = this.hints();
      const isUsedBefore = isRepeated(name, lastGroups);
      const hasStock = isInStock(name, inStock);
      const tone = isUsedBefore ? 'working' : hasStock ? 'success' : 'neutral';
      return { name, isUsedBefore, hasStock, tone };
    }),
  );
  protected readonly repeated = computed(() =>
    this.groups()
      .filter(({ isUsedBefore }) => isUsedBefore)
      .map(({ name }) => name)
      .join(', '),
  );
  // Bệnh tài liệu không có cách chữa
  protected readonly advice = computed(() =>
    isSameDisease(this.diagnosis().disease, VI.pests.healthy)
      ? VI.treatment.healthy
      : (this.entry()?.advice ?? VI.treatment.unknown),
  );
}
