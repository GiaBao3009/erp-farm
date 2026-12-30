import { DatePipe } from '@angular/common';
import { Component, computed, inject, input, output, signal } from '@angular/core';

import { apiErrorMessage } from '~/shared/api-error';
import { VI } from '~/shared/i18n/vi';
import { isSameDisease } from '~/shared/pest-library/find-entry';
import { VN_TIMEZONE } from '~/shared/vn-time';

import { DiagnosesService } from '../../diagnoses.service';
import { Diagnosis } from '../../diagnoses.type';

// Ghi bệnh thật của một ảnh: AI đúng, AI sai thì chọn bệnh, hoặc chưa rõ
@Component({
  imports: [DatePipe],
  selector: 'app-disease-box',
  styleUrl: './disease-box.scss',
  templateUrl: './disease-box.html',
})
export class DiseaseBox {
  readonly diagnosis = input.required<Diagnosis>();
  readonly canEdit = input.required<boolean>();
  readonly saved = output<void>();

  private readonly diagnosesService = inject(DiagnosesService);

  protected readonly text = VI.pests;
  protected readonly timezone = VN_TIMEZONE;
  protected readonly firstGuess = computed(() => this.diagnosis().guesses[0]?.disease);
  // Đang sửa kết quả đã ghi
  protected readonly isEditing = signal(false);
  protected readonly isPicking = signal(false);
  protected readonly picked = signal<string | undefined>(undefined);
  protected readonly otherName = signal('');
  protected readonly isBusy = signal(false);
  protected readonly error = signal<string | undefined>(undefined);
  // AI nói sai thì không cho chọn lại đúng bệnh đó
  protected readonly choices = computed(() => [
    ...VI.pests.diseases.filter((name) => name !== this.firstGuess()),
    VI.pests.otherDisease,
  ]);

  // Tên bệnh mới đang chờ xác nhận, vì đổi bệnh thì bỏ kết quả xử lý đã ghi
  protected readonly pending = signal<{ disease: string | null } | undefined>(undefined);

  protected pick(name: string): void {
    this.picked.set(name);
    this.error.set(undefined);
  }

  protected close(): void {
    this.isEditing.set(false);
    this.isPicking.set(false);
    this.picked.set(undefined);
    this.otherName.set('');
    this.pending.set(undefined);
    this.error.set(undefined);
  }

  protected savePicked(): void {
    const picked = this.picked();
    const name = picked === VI.pests.otherDisease ? this.otherName().trim() : picked;
    if (!name) {
      this.error.set(VI.pests.diseaseRequired);
      return;
    }
    this.request(name);
  }

  // Đã ghi kết quả xử lý mà đổi sang bệnh khác thì hỏi lại. `null` là đã xem mà vẫn chưa rõ
  protected request(disease: string | null): void {
    const { disease: before, treatment } = this.diagnosis();
    if (treatment && !isSameDisease(before, disease ?? '')) {
      this.pending.set({ disease });
      return;
    }
    void this.save(disease);
  }

  protected async save(disease: string | null): Promise<void> {
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.error.set(undefined);
    try {
      await this.diagnosesService.verify(this.diagnosis().id, disease);
      this.close();
      this.saved.emit();
    } catch (error) {
      this.error.set(apiErrorMessage(error));
    } finally {
      this.isBusy.set(false);
    }
  }
}
