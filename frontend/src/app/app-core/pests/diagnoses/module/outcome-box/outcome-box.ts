import { Component, computed, input, output, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';
import { findEntry } from '~/shared/pest-library/find-entry';
import { Outcome, Treatment } from '~/shared/pest-library/library.type';
import { medicineText, stepsText } from '~/shared/pest-library/success-list/success-list';

const OUTCOMES: readonly Outcome[] = ['cured', 'better', 'not_better'];

// Ghi kết quả xử lý một bệnh: cây ra sao, đã làm gì, nhóm thuốc nào
@Component({
  imports: [RouterLink],
  selector: 'app-outcome-box',
  styleUrl: './outcome-box.scss',
  templateUrl: './outcome-box.html',
})
export class OutcomeBox {
  readonly disease = input.required<string>();
  readonly treatment = input.required<Treatment | null>();
  readonly canEdit = input.required<boolean>();
  readonly isBusy = input.required<boolean>();
  readonly serverError = input<string>();
  readonly saved = output<Treatment>();

  protected readonly text = VI.treatment;
  protected readonly common = VI.common;
  protected readonly outcomes = OUTCOMES.map((value) => ({
    value,
    label: VI.treatment.outcomes[value],
  }));
  private readonly entry = computed(() => findEntry(this.disease()));
  protected readonly steps = computed(() => this.entry()?.cure?.steps ?? VI.treatment.commonSteps);
  protected readonly groups = computed(() => [
    { value: 'none', label: VI.treatment.groups.none },
    ...(this.entry()?.cure?.groups ?? []).map((name) => ({ value: name, label: name })),
    { value: 'other', label: VI.treatment.groups.other },
  ]);
  protected readonly libraryId = computed(() => this.entry()?.id ?? this.disease());

  // Đang ghi. Trống là chưa mở ô ghi
  protected readonly draft = signal<
    { outcome?: Outcome; steps: string[]; note: string; group: string } | undefined
  >(undefined);
  protected readonly error = signal<string | undefined>(undefined);
  protected readonly isFailed = computed(() => this.treatment()?.outcome === 'not_better');
  protected readonly result = computed(() => {
    const treatment = this.treatment();
    if (!treatment) return undefined;
    const label = VI.treatment.outcomes[treatment.outcome];
    return {
      title:
        treatment.outcome === 'not_better'
          ? `${label}. ${VI.treatment.notSaved}`
          : `${label}. ${VI.treatment.savedIn} ${this.entry()?.name ?? this.disease()}.`,
      done: stepsText(treatment),
      medicine: medicineText(treatment),
    };
  });

  protected open(): void {
    const treatment = this.treatment();
    this.error.set(undefined);
    this.draft.set(treatment ? { ...treatment } : { steps: [], note: '', group: '' });
  }

  close(): void {
    this.draft.set(undefined);
  }

  protected change(change: Partial<Treatment>): void {
    this.error.set(undefined);
    this.draft.update((draft) => draft && { ...draft, ...change });
  }

  protected toggleStep(step: string): void {
    const steps = this.draft()?.steps ?? [];
    this.change({
      steps: steps.includes(step) ? steps.filter((other) => other !== step) : [...steps, step],
    });
  }

  protected save(): void {
    const draft = this.draft();
    if (!draft || this.isBusy()) return;
    const { group, outcome, steps } = draft;
    const note = draft.note.trim();
    if (!outcome) return this.error.set(VI.treatment.outcomeRequired);
    if (steps.length === 0 && !note) return this.error.set(VI.treatment.stepsRequired);
    if (!group) return this.error.set(VI.treatment.groupRequired);
    this.saved.emit({ outcome, steps, note, group });
  }
}
