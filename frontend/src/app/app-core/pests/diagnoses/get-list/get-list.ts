import { DatePipe } from '@angular/common';
import { Component, computed, effect, inject, linkedSignal, signal } from '@angular/core';
import { form, FormField, FormRoot, maxLength } from '@angular/forms/signals';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { createRequestId } from '~/shared/request-id';
import { submission } from '~/shared/submission';
import { VN_TIMEZONE } from '~/shared/vn-time';

import { DiagnosesService } from '../diagnoses.service';
import { ShrunkPhoto, shrinkPhoto } from '../shrink-photo';

// Chụp chỗ nghi bị sâu bệnh và xem lại các lần chụp. Chưa nối dịch vụ AI nên chưa có tên bệnh
@Component({
  imports: [DatePipe, EmptyState, FormField, FormRoot, Icon],
  selector: 'app-diagnoses-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);
  private readonly diagnosesService = inject(DiagnosesService);

  protected readonly text = VI.pests;
  protected readonly common = VI.common;
  protected readonly timezone = VN_TIMEZONE;
  protected readonly canCreate = computed(() => this.auth.can('pests.diagnoses', 'create'));
  protected readonly canDelete = computed(() => this.auth.can('pests.diagnoses', 'delete'));
  protected readonly plots = this.diagnosesService.getPlots();

  // Ảnh vừa chụp, chưa lưu
  protected readonly draft = signal<(ShrunkPhoto & { requestId: string }) | undefined>(undefined);
  protected readonly draftUrl = computed(() => jpegUrl(this.draft()?.photo ?? ''));
  protected readonly isReading = signal(false);
  protected readonly photoError = signal<string | undefined>(undefined);
  protected readonly serverError = signal<string | undefined>(undefined);
  private readonly model = signal({ plotId: '', note: '' });
  protected readonly photoForm = form(
    this.model,
    (path) => maxLength(path.note, 500),
    submission(this.serverError, () => this.save()),
  );

  // Lịch sử. Đổi thời gian thì về trang 1
  protected readonly days = signal('30');
  protected readonly daysField = form(this.days);
  protected readonly page = linkedSignal({ source: this.days, computation: () => 1 });
  protected readonly diagnoses = this.diagnosesService.getDiagnoses(this.days, this.page);
  protected readonly items = computed(() =>
    this.diagnoses.hasValue()
      ? this.diagnoses.value().items.map((item) => ({
          ...item,
          place: item.plotName ? `${item.hillName}, ${item.plotName}` : VI.pests.noPlot,
          thumbnailUrl: jpegUrl(item.thumbnail),
        }))
      : [],
  );
  protected readonly hasMore = computed(
    () => this.diagnoses.hasValue() && this.diagnoses.value().hasMore,
  );
  protected readonly errorMessage = computed(() => errorText(this.diagnoses.error()));

  // Dòng đang mở xem ảnh lớn
  protected readonly openId = signal<string | undefined>(undefined);
  protected readonly photo = this.diagnosesService.getPhoto(this.openId);
  protected readonly photoUrl = signal<string | undefined>(undefined);
  protected readonly openError = computed(() => errorText(this.photo.error()));
  protected readonly confirmingId = signal<string | undefined>(undefined);
  protected readonly isBusy = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);

  constructor() {
    // Địa chỉ tạm của ảnh lớn, đóng ảnh thì trả lại bộ nhớ
    effect((onCleanup) => {
      const blob = this.photo.hasValue() ? this.photo.value() : undefined;
      const url = blob && URL.createObjectURL(blob);
      this.photoUrl.set(url);
      onCleanup(() => {
        if (url) URL.revokeObjectURL(url);
      });
    });
  }

  protected async readPhoto(input: HTMLInputElement): Promise<void> {
    const file = input.files?.[0];
    // Chọn lại đúng ảnh cũ thì trình duyệt vẫn báo có thay đổi
    input.value = '';
    if (!file) return;
    // Bước 1: Thu nhỏ ảnh trên máy
    this.isReading.set(true);
    this.photoError.set(undefined);
    this.serverError.set(undefined);
    try {
      this.draft.set({ ...(await shrinkPhoto(file)), requestId: createRequestId() });
    } catch {
      // Bước 2: File không phải ảnh, hoặc máy không đọc được loại ảnh này
      this.photoError.set(this.text.photoInvalid);
    } finally {
      this.isReading.set(false);
    }
  }

  protected discard(): void {
    this.draft.set(undefined);
    this.serverError.set(undefined);
  }

  protected toggle(id: string): void {
    this.confirmingId.set(undefined);
    this.openId.update((openId) => (openId === id ? undefined : id));
  }

  protected async remove(id: string): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.actionError.set(undefined);
    try {
      // Bước 2: Xóa
      await this.diagnosesService.remove(id);
      this.openId.set(undefined);
    } catch (error) {
      this.actionError.set(apiErrorMessage(error));
    } finally {
      // Bước 3: Tải lại lịch sử
      this.confirmingId.set(undefined);
      this.isBusy.set(false);
      this.diagnoses.reload();
    }
  }

  private async save(): Promise<void> {
    const draft = this.draft();
    if (!draft) return;
    // Bước 1: Lưu ảnh
    const { plotId, note } = this.photoForm().value();
    await this.diagnosesService.create({ ...draft, plotId: plotId || null, note });
    // Bước 2: Dọn form, giữ đồi để chụp tiếp. Tải lại lịch sử
    this.draft.set(undefined);
    this.model.update((value) => ({ ...value, note: '' }));
    this.page.set(1);
    this.diagnoses.reload();
  }
}

function jpegUrl(base64: string): string {
  return `data:image/jpeg;base64,${base64}`;
}

function errorText(error: unknown): string | undefined {
  return error ? apiErrorMessage(error) : undefined;
}
