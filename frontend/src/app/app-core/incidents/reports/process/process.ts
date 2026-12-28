import { Component, computed, inject, signal } from '@angular/core';
import { form, FormField, FormRoot, maxLength, required } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { DraftStore } from '~/shared/draft-store';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { PhotoPicker } from '~/shared/photo-picker/photo-picker';
import { createRequestId } from '~/shared/request-id';
import { jpegUrl, ShrunkPhoto } from '~/shared/shrink-photo';
import { submission } from '~/shared/submission';

import { ReportsService } from '../reports.service';

// Báo sự cố: chuyện gì, ở đồi nào, có thể kèm ảnh
@Component({
  imports: [FieldError, FormField, FormRoot, PhotoPicker, RouterLink],
  selector: 'app-reports-process',
  styleUrl: './process.scss',
  templateUrl: './process.html',
})
export class Process {
  private readonly router = inject(Router);
  private readonly reportsService = inject(ReportsService);

  protected readonly text = VI.incidents;
  protected readonly aiText = VI.assistant;
  protected readonly photoText = VI.photo;
  protected readonly common = VI.common;
  protected readonly plots = this.reportsService.getPlots();
  protected readonly plotOptions = computed(() =>
    this.plots.hasValue() ? this.plots.value() : [],
  );
  // Nói AI điền sẵn
  protected readonly draft = inject(DraftStore).takeIncident();

  // Mất sóng gửi lại vẫn một mã, máy chủ không ghi hai lần
  private readonly requestId = createRequestId();
  protected readonly photo = signal<ShrunkPhoto | null>(this.draft?.photo ?? null);
  protected readonly photoUrl = computed(() => {
    const photo = this.photo();
    return photo && jpegUrl(photo.thumbnail);
  });
  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly incidentForm = form(
    signal({ description: this.draft?.description ?? '', plotId: this.draft?.plotId ?? '' }),
    (path) => {
      required(path.description, { message: VI.common.required });
      maxLength(path.description, 500);
    },
    submission(this.serverError, () => this.save()),
  );

  private async save(): Promise<void> {
    // Bước 1: Lưu
    const { description, plotId } = this.incidentForm().value();
    await this.reportsService.create({
      requestId: this.requestId,
      description,
      plotId: plotId || null,
      photo: this.photo(),
    });
    // Bước 2: Về danh sách
    await this.router.navigateByUrl('/incidents/reports/get-list');
  }
}
