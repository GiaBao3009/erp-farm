import { Component, computed, inject, linkedSignal, signal } from '@angular/core';
import { form, FormField, FormRoot, required } from '@angular/forms/signals';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { submission } from '~/shared/submission';

import { AiModelsService } from '../ai-models.service';
import { AiTask } from '../ai-models.type';

const TASKS: readonly AiTask[] = ['voice', 'bill', 'label', 'advice', 'pest'];

// Chọn model Gemini cho từng loại việc AI làm
@Component({
  imports: [FieldError, FormField, FormRoot, RouterLink],
  selector: 'app-ai-models-main',
  templateUrl: './main.html',
})
export class Main {
  private readonly auth = inject(AuthService);
  private readonly aiModelsService = inject(AiModelsService);

  protected readonly text = VI.aiModels;
  protected readonly common = VI.common;
  protected readonly tasks = TASKS;
  protected readonly canUpdate = computed(() => this.auth.can('settings.ai-models', 'update'));
  protected readonly settings = this.aiModelsService.getSettings();
  protected readonly data = computed(() =>
    this.settings.hasValue() ? this.settings.value() : undefined,
  );
  protected readonly loadError = computed(() => {
    const error = this.settings.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  private readonly saved = computed<Record<AiTask, string>>(() => {
    const modelOf = (task: AiTask) =>
      this.data()?.models.find((item) => item.task === task)?.model ?? '';
    return {
      voice: modelOf('voice'),
      bill: modelOf('bill'),
      label: modelOf('label'),
      advice: modelOf('advice'),
      pest: modelOf('pest'),
    };
  });
  // Model đang chọn vẫn có trong ô chọn dù Google không liệt kê nữa
  protected readonly choices = computed(() => {
    const available = this.data()?.available ?? [];
    return available.length > 0
      ? [...new Set([...Object.values(this.saved()), ...available])].sort()
      : [];
  });

  protected readonly isSaved = signal(false);
  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly modelForm = form(
    linkedSignal(() => this.saved()),
    (path) => {
      required(path.voice, { message: VI.common.required });
      required(path.bill, { message: VI.common.required });
      required(path.label, { message: VI.common.required });
      required(path.advice, { message: VI.common.required });
      required(path.pest, { message: VI.common.required });
    },
    submission(this.serverError, () => this.save()),
  );

  private async save(): Promise<void> {
    // Bước 1: Chỉ gửi loại việc đã đổi model
    this.isSaved.set(false);
    const value = this.modelForm().value();
    for (const task of TASKS) {
      const model = value[task].trim();
      if (model !== this.saved()[task]) await this.aiModelsService.update(task, model);
    }
    // Bước 2: Tải lại
    this.settings.reload();
    this.isSaved.set(true);
  }
}
