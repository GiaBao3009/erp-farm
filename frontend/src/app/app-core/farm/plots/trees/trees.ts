import { DatePipe } from '@angular/common';
import { Component, computed, inject, input, signal } from '@angular/core';
import {
  form,
  FormField,
  FormRoot,
  max,
  maxLength,
  min,
  required,
  validate,
} from '@angular/forms/signals';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { createRequestId } from '~/shared/request-id';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';

import { PlotsService } from '../plots.service';
import { TreeChangeKind } from '../plots.type';

interface TreeForm {
  requestId: string;
  kind: TreeChangeKind;
  quantity: number | null;
  changedOn: string;
  note: string;
}

// Sổ cây của một đồi: số cây đang sống, mỗi lần chết hoặc trồng dặm một dòng
@Component({
  imports: [DatePipe, FieldError, FormField, FormRoot, Icon, RouterLink],
  selector: 'app-plots-trees',
  styleUrl: './trees.scss',
  templateUrl: './trees.html',
})
export class Trees {
  private readonly auth = inject(AuthService);
  private readonly plotsService = inject(PlotsService);

  // Lấy từ URL
  readonly plotId = input.required<string>();

  protected readonly text = VI.trees;
  protected readonly common = VI.common;
  protected readonly kinds: readonly TreeChangeKind[] = ['dead', 'replanted'];
  protected readonly canCreate = computed(() => this.auth.can('farm.plots', 'create'));
  protected readonly canDelete = computed(() => this.auth.can('farm.plots', 'delete'));
  protected readonly trees = this.plotsService.getTrees(this.plotId);
  protected readonly book = computed(() =>
    this.trees.hasValue() ? this.trees.value() : undefined,
  );
  protected readonly loadError = computed(() => {
    const error = this.trees.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  private readonly model = signal<TreeForm>(emptyForm('dead'));
  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly treeForm = form(
    this.model,
    (path) => {
      required(path.quantity, { message: VI.common.required });
      min(path.quantity, 1, { message: VI.trees.quantityInvalid });
      max(path.quantity, 100_000, { message: VI.trees.quantityInvalid });
      required(path.changedOn, { message: VI.common.required });
      validate(path.changedOn, ({ value }) =>
        value() > vnToday() ? { kind: 'future', message: VI.trees.dateInvalid } : undefined,
      );
      maxLength(path.note, 500);
    },
    submission(this.serverError, () => this.save()),
  );

  protected readonly confirmingId = signal<string | undefined>(undefined);
  protected readonly isBusy = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);

  protected async remove(id: string): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.actionError.set(undefined);
    try {
      // Bước 2: Xóa, máy chủ trả số cây lại như cũ
      await this.plotsService.removeTreeChange(id);
    } catch (error) {
      this.actionError.set(apiErrorMessage(error));
    } finally {
      // Bước 3: Tải lại
      this.confirmingId.set(undefined);
      this.isBusy.set(false);
      this.trees.reload();
    }
  }

  private async save(): Promise<void> {
    const { quantity, ...value } = this.treeForm().value();
    if (quantity === null) return;
    // Bước 1: Lưu
    await this.plotsService.addTreeChange({ ...value, quantity, plotId: this.plotId() });
    // Bước 2: Dọn form, giữ loại vừa chọn. Tải lại số cây
    this.treeForm().reset(emptyForm(value.kind));
    this.trees.reload();
  }
}

// Mất sóng gửi lại vẫn một mã, lưu xong mới đổi mã mới
function emptyForm(kind: TreeChangeKind): TreeForm {
  return { requestId: createRequestId(), kind, quantity: null, changedOn: vnToday(), note: '' };
}
