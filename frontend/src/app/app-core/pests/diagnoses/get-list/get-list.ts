import { DatePipe } from '@angular/common';
import { Component, computed, effect, inject, linkedSignal, signal } from '@angular/core';
import { form, FormField, FormRoot, maxLength } from '@angular/forms/signals';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { findEntry, isSameDisease, successesOf } from '~/shared/pest-library/find-entry';
import { Treatment } from '~/shared/pest-library/library.type';
import { PhotoPicker } from '~/shared/photo-picker/photo-picker';
import { createRequestId } from '~/shared/request-id';
import { jpegUrl, ShrunkPhoto } from '~/shared/shrink-photo';
import { submission } from '~/shared/submission';
import { VN_TIMEZONE } from '~/shared/vn-time';

import { DiagnosesService } from '../diagnoses.service';
import { Diagnosis, DiagnosisState } from '../diagnoses.type';
import { CureBox } from '../module/cure-box/cure-box';
import { DiseaseBox } from '../module/disease-box/disease-box';
import { OutcomeBox } from '../module/outcome-box/outcome-box';

// Chụp chỗ nghi bị sâu bệnh, AI nêu bệnh nghi ngờ, người ở vườn ghi bệnh thật
@Component({
  imports: [
    CureBox,
    DatePipe,
    DiseaseBox,
    EmptyState,
    FormField,
    FormRoot,
    OutcomeBox,
    PhotoPicker,
  ],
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
  protected readonly canVerify = computed(() => this.auth.can('pests.diagnoses', 'update'));
  protected readonly canAssign = computed(() => this.auth.can('labor.attendance', 'create'));
  protected readonly summary = this.diagnosesService.getSummary();
  protected readonly plots = this.diagnosesService.getPlots();

  // Ảnh vừa chụp, chưa lưu
  protected readonly draft = signal<(ShrunkPhoto & { requestId: string }) | undefined>(undefined);
  protected readonly draftUrl = computed(() => jpegUrl(this.draft()?.photo ?? ''));
  protected readonly serverError = signal<string | undefined>(undefined);
  private readonly model = signal({ plotId: '', note: '' });
  protected readonly photoForm = form(
    this.model,
    (path) => maxLength(path.note, 500),
    submission(this.serverError, () => this.save()),
  );

  // Lịch sử. Đổi thời gian, bộ lọc thì về trang 1
  protected readonly days = signal('30');
  protected readonly daysField = form(this.days);
  protected readonly state = signal<DiagnosisState | ''>('');
  protected readonly page = linkedSignal({
    source: () => [this.days(), this.state()],
    computation: () => 1,
  });
  protected readonly diagnoses = this.diagnosesService.getDiagnoses(
    this.days,
    this.state,
    this.page,
  );
  protected readonly items = computed(() =>
    this.diagnoses.hasValue()
      ? this.diagnoses.value().items.map((item) => ({
          ...item,
          place: item.hillName ?? VI.pests.noPlot,
          thumbnailUrl: jpegUrl(item.thumbnail),
          verdict: verdictOf(item),
          canTreat: !!item.disease && !isSameDisease(item.disease, VI.pests.healthy),
          deleteText: deleteTextOf(item),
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
  // Đã rõ bệnh và tài liệu có nêu nhóm thuốc thì mới hỏi Kho, lần phun trước
  protected readonly medicines = this.diagnosesService.getMedicines(() => {
    const open = this.items().find(({ id }) => id === this.openId());
    return open && findEntry(open.disease)?.cure?.groups.length ? open.id : undefined;
  });
  protected readonly hints = computed(() =>
    this.medicines.hasValue() ? this.medicines.value() : { inStock: [], lastGroups: [] },
  );
  private readonly successList = this.diagnosesService.getSuccesses();
  // Những lần khác đã xử lý đúng bệnh này
  protected readonly successes = computed(() => {
    const open = this.items().find(({ id }) => id === this.openId());
    if (!open?.disease || !this.successList.hasValue()) return [];
    return successesOf(this.successList.value(), open.disease).filter(({ id }) => id !== open.id);
  });
  protected readonly outcomeError = signal<string | undefined>(undefined);
  protected readonly confirmingId = signal<string | undefined>(undefined);
  protected readonly isBusy = signal(false);
  // Ảnh đang chờ AI trả lời
  protected readonly askingId = signal<string | undefined>(undefined);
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

  protected keep(photo: ShrunkPhoto): void {
    this.serverError.set(undefined);
    this.draft.set({ ...photo, requestId: createRequestId() });
  }

  protected discard(): void {
    this.draft.set(undefined);
    this.serverError.set(undefined);
  }

  protected toggle(id: string): void {
    this.confirmingId.set(undefined);
    this.outcomeError.set(undefined);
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
      this.reload();
    }
  }

  // Ghi kết quả xử lý. Lưu được thì lịch sử tải lại, ô ghi đóng
  protected async saveOutcome(id: string, treatment: Treatment, box: OutcomeBox): Promise<void> {
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.outcomeError.set(undefined);
    try {
      await this.diagnosesService.saveOutcome(id, treatment);
      box.close();
      this.reload();
    } catch (error) {
      this.outcomeError.set(apiErrorMessage(error));
    } finally {
      this.isBusy.set(false);
    }
  }

  // Hỏi AI. Lỗi thì ảnh vẫn còn, bấm hỏi lại được
  protected async ask(id: string): Promise<void> {
    if (this.askingId()) return;
    this.askingId.set(id);
    this.actionError.set(undefined);
    try {
      await this.diagnosesService.ask(id);
    } catch (error) {
      this.actionError.set(apiErrorMessage(error));
    } finally {
      this.askingId.set(undefined);
      this.reload();
    }
  }

  protected reload(): void {
    this.diagnoses.reload();
    this.summary.reload();
    this.successList.reload();
  }

  private async save(): Promise<void> {
    const draft = this.draft();
    if (!draft) return;
    // Bước 1: Lưu ảnh
    const { plotId, note } = this.photoForm().value();
    const id = await this.diagnosesService.create({ ...draft, plotId: plotId || null, note });
    // Bước 2: Dọn form, giữ đồi để chụp tiếp. Tải lại lịch sử
    this.draft.set(undefined);
    this.model.update((value) => ({ ...value, note: '' }));
    this.state.set('');
    this.page.set(1);
    this.reload();
    // Bước 3: Mở ảnh vừa lưu và hỏi AI, không bắt chờ
    if (id && this.summary.value().isEnabled) {
      this.openId.set(id);
      void this.ask(id);
    }
  }
}

function errorText(error: unknown): string | undefined {
  return error ? apiErrorMessage(error) : undefined;
}

// Nhãn tình trạng của một ảnh
function verdictOf(item: Diagnosis): { label: string; tone: string } {
  const { verdict } = VI.pests;
  if (item.isRight) return { label: `${verdict.right} ${item.disease}`, tone: 'success' };
  if (item.isRight === false) return { label: `${verdict.wrong} ${item.disease}`, tone: 'danger' };
  if (item.disease) return { label: `${verdict.known} ${item.disease}`, tone: 'success' };
  return { label: item.isUnsure ? verdict.unsure : verdict.waiting, tone: 'working' };
}

// Câu hỏi lại trước khi xóa, nói rõ mất gì
function deleteTextOf({ disease, treatment }: Diagnosis): string {
  if (treatment && treatment.outcome !== 'not_better') return VI.pests.deleteTreatedConfirm;
  return disease ? VI.pests.deleteKnownConfirm : VI.pests.deleteConfirm;
}
