import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { form, FormField, FormRoot, maxLength, required } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { DeleteBox } from '~/shared/delete-box/delete-box';
import { FARM_LOG_KINDS, FarmLogKind } from '~/shared/farm-work';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { submission } from '~/shared/submission';

import { GuidesService } from '../guides.service';

const LIST_URL = '/farm/guides/get-list';

interface TaskForm {
  stageId: string;
  name: string;
  kind: FarmLogKind | '';
  note: string;
}

// Thêm, sửa việc nên làm của một giai đoạn
@Component({
  imports: [DeleteBox, FieldError, FormField, FormRoot, RouterLink],
  selector: 'app-guides-process',
  templateUrl: './process.html',
})
export class Process {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);
  private readonly guidesService = inject(GuidesService);

  // Lấy từ URL: có id là sửa. Thêm mới thì có sẵn giai đoạn: ?stageId=...
  readonly id = input<string>();
  readonly stageId = input<string>();

  protected readonly text = VI.guides;
  protected readonly common = VI.common;
  protected readonly kinds = FARM_LOG_KINDS;
  protected readonly kindNames = VI.farmLogs.kinds;
  protected readonly guide = this.guidesService.getGuide();
  private readonly saved = computed(() =>
    this.guide.hasValue() ? this.guide.value().tasks.find(({ id }) => id === this.id()) : undefined,
  );
  protected readonly loadError = computed(() => {
    const error = this.guide.error();
    if (error) return apiErrorMessage(error);
    return this.id() && this.guide.hasValue() && !this.saved() ? VI.common.notFound : undefined;
  });

  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly taskForm = form(
    linkedSignal<TaskForm>(() => {
      const task = this.saved();
      return {
        stageId: task?.stageId ?? this.stageId() ?? '',
        name: task?.name ?? '',
        kind: task?.kind ?? '',
        note: task?.note ?? '',
      };
    }),
    (path) => {
      required(path.stageId, { message: VI.common.required });
      required(path.name, { message: VI.common.required });
      maxLength(path.name, 100, { message: VI.guides.nameInvalid });
      required(path.kind, { message: VI.common.required });
      maxLength(path.note, 500, { message: VI.guides.noteInvalid });
    },
    submission(this.serverError, () => this.save()),
  );

  protected readonly canDelete = computed(
    () => !!this.id() && this.auth.can('farm.guides', 'delete'),
  );
  protected readonly deleteError = signal<string | undefined>(undefined);

  protected async deleteTask(): Promise<void> {
    const id = this.id();
    if (!id) return;
    try {
      await this.guidesService.deleteTask(id);
      await this.router.navigateByUrl(LIST_URL);
    } catch (error) {
      this.deleteError.set(apiErrorMessage(error));
    }
  }

  private async save(): Promise<void> {
    const { kind, ...rest } = this.taskForm().value();
    // Form đã bắt chọn loại việc
    if (!kind) return;
    // Bước 1: Lưu
    await this.guidesService.saveTask(this.id(), { ...rest, kind });
    // Bước 2: Về cẩm nang
    await this.router.navigateByUrl(LIST_URL);
  }
}
