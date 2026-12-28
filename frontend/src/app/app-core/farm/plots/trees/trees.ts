import { DatePipe } from '@angular/common';
import { Component, computed, ElementRef, inject, input, signal, viewChild } from '@angular/core';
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
import { Photo } from '~/shared/photo/photo';
import { PhotoPicker } from '~/shared/photo-picker/photo-picker';
import { createRequestId } from '~/shared/request-id';
import { jpegUrl, ShrunkPhoto } from '~/shared/shrink-photo';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';

import { PlotsService, treePhotoUrl } from '../plots.service';
import { TreeChange, TreeChangeKind } from '../plots.type';

// Trồng thêm, không thay cho cây chết nào trong danh sách
const ELSEWHERE = 'elsewhere';

interface TreeForm {
  requestId: string;
  kind: TreeChangeKind;
  quantity: number | null;
  changedOn: string;
  note: string;
  place: string;
  // Trống là chưa chọn
  deadChangeId: string;
}

// Sổ cây của một đồi: số cây đang sống, chỗ nào chưa dặm, mỗi lần chết hoặc trồng dặm một dòng
@Component({
  imports: [DatePipe, FieldError, FormField, FormRoot, Icon, Photo, PhotoPicker, RouterLink],
  selector: 'app-plots-trees',
  styleUrl: './trees.scss',
  templateUrl: './trees.html',
})
export class Trees {
  private readonly auth = inject(AuthService);
  private readonly plotsService = inject(PlotsService);

  // Lấy từ URL
  readonly plotId = input.required<string>();

  private readonly formCard = viewChild<ElementRef<HTMLElement>>('formCard');

  protected readonly text = VI.trees;
  protected readonly photoText = VI.photo;
  protected readonly elsewhere = ELSEWHERE;
  protected readonly photoUrl = treePhotoUrl;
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

  protected readonly photo = signal<ShrunkPhoto | null>(null);
  protected readonly thumbnailUrl = computed(() => {
    const photo = this.photo();
    return photo && jpegUrl(photo.thumbnail);
  });
  protected readonly openPhotoId = signal<string | undefined>(undefined);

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
      maxLength(path.place, 200);
      validate(path.deadChangeId, ({ value }) =>
        this.canChooseDead() && !value()
          ? { kind: 'required', message: VI.trees.chooseDead }
          : undefined,
      );
    },
    submission(this.serverError, () => this.save()),
  );

  // Đang ghi trồng dặm mà đồi còn chỗ chưa dặm thì phải chọn dặm vào chỗ nào
  protected canChooseDead(): boolean {
    return this.model().kind === 'replanted' && !!this.book()?.missing.length;
  }

  protected readonly confirmingId = signal<string | undefined>(undefined);
  protected readonly isBusy = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);

  // Bấm "Đã dặm" ở một chỗ: điền sẵn form, chỉ còn bấm Lưu
  protected replant(change: TreeChange): void {
    this.model.update((value) => ({ ...value, kind: 'replanted' }));
    this.chooseDead(change.id);
    this.formCard()?.nativeElement.scrollIntoView({ behavior: 'smooth', block: 'center' });
  }

  protected chooseDead(id: string): void {
    const dead = this.book()?.missing.find((change) => change.id === id);
    this.model.update((value) => ({
      ...value,
      deadChangeId: id,
      quantity: dead?.missing ?? value.quantity,
    }));
  }

  protected togglePhoto(id: string): void {
    this.openPhotoId.update((openId) => (openId === id ? undefined : id));
  }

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
    const { quantity, place, deadChangeId, ...value } = this.treeForm().value();
    if (quantity === null) return;
    // Bước 1: Lưu. Vị trí, ảnh là của cây chết; trồng dặm thì nối tới chỗ đã chọn
    const isDead = value.kind === 'dead';
    const isElsewhere = !this.canChooseDead() || deadChangeId === ELSEWHERE;
    await this.plotsService.addTreeChange({
      ...value,
      quantity,
      plotId: this.plotId(),
      place: isDead ? place : '',
      photo: isDead ? this.photo() : null,
      deadChangeId: isElsewhere ? null : deadChangeId,
    });
    // Bước 2: Dọn form, giữ loại vừa chọn. Tải lại số cây
    this.treeForm().reset(emptyForm(value.kind));
    this.photo.set(null);
    this.trees.reload();
  }
}

// Mất sóng gửi lại vẫn một mã, lưu xong mới đổi mã mới
function emptyForm(kind: TreeChangeKind): TreeForm {
  return {
    requestId: createRequestId(),
    kind,
    quantity: null,
    changedOn: vnToday(),
    note: '',
    place: '',
    deadChangeId: '',
  };
}
