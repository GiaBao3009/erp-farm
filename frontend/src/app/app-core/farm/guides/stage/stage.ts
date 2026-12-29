import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { form, FormField, FormRoot, required, validate } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { apiErrorMessage } from '~/shared/api-error';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';

import { GuidesService } from '../guides.service';
import { TreeGroup } from '../guides.type';
import { hillGuide, stageChoices } from '../guides.view';

const GROUPS: readonly TreeGroup[] = ['young', 'fruiting'];

// Chọn giai đoạn cho một đồi
@Component({
  imports: [FieldError, FormField, FormRoot, RouterLink],
  selector: 'app-guides-stage',
  styleUrl: './stage.scss',
  templateUrl: './stage.html',
})
export class Stage {
  private readonly router = inject(Router);
  private readonly guidesService = inject(GuidesService);

  readonly hillId = input.required<string>();

  protected readonly text = VI.guides;
  protected readonly common = VI.common;
  protected readonly today = vnToday();
  protected readonly guide = this.guidesService.getGuide();
  protected readonly loadError = computed(() => {
    const error = this.guide.error();
    if (error) return apiErrorMessage(error);
    return this.guide.hasValue() && !this.hill() ? VI.common.notFound : undefined;
  });
  protected readonly hill = computed(() =>
    this.guide.hasValue()
      ? this.guide.value().hills.find(({ hillId }) => hillId === this.hillId())
      : undefined,
  );
  private readonly choices = computed(() => {
    const hill = this.hill();
    return hill ? stageChoices(this.guide.value()!.stages, hill) : [];
  });
  protected readonly groups = computed(() =>
    GROUPS.map((group) => ({
      group,
      stages: this.choices().filter(({ treeGroup }) => treeGroup === group),
    })).filter(({ stages }) => stages.length > 0),
  );

  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly stageForm = form(
    linkedSignal(() => {
      // Mở ra là để đổi, nên chọn sẵn giai đoạn kế tiếp (nếu chọn được), bắt đầu từ hôm nay
      const view = this.hill() && hillGuide(this.guide.value()!, this.hillId());
      const stage = [view?.nextStage, view?.stage].find(
        (item) => item && this.choices().some(({ id }) => id === item.id),
      );
      return { stageId: stage?.id ?? '', startedOn: this.today };
    }),
    (path) => {
      required(path.stageId, { message: VI.common.required });
      required(path.startedOn, { message: VI.common.required });
      validate(path.startedOn, ({ value }) =>
        value() > this.today ? { kind: 'future', message: VI.guides.startedOnInvalid } : undefined,
      );
    },
    submission(this.serverError, () => this.save()),
  );

  private async save(): Promise<void> {
    // Bước 1: Lưu giai đoạn
    await this.guidesService.setStage(this.hillId(), this.stageForm().value());
    // Bước 2: Về cẩm nang của đồi đó
    await this.router.navigate(['/farm/guides/get-list'], {
      queryParams: { hillId: this.hillId() },
    });
  }
}
