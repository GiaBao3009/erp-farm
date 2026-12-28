import { Component, computed, DestroyRef, inject, signal } from '@angular/core';
import { form, FormField, FormRoot, maxLength } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { DraftStore } from '~/shared/draft-store';
import { VI } from '~/shared/i18n/vi';
import { Icon, IconName } from '~/shared/icon/icon';
import { PhotoPicker } from '~/shared/photo-picker/photo-picker';
import { ShrunkPhoto } from '~/shared/shrink-photo';
import { vnToday } from '~/shared/vn-time';

import { AssistantService } from '../assistant.service';
import { BillAnswer, IncidentAnswer, TaskAnswer } from '../assistant.type';
import { BillForm } from '../module/bill-form/bill-form';
import { Recorder } from '../recorder';

// Máy chủ nhận đoạn ghi âm tối đa 1 phút, dừng sớm một chút cho chắc
const MAX_RECORDING_MS = 58_000;

type Step = 'idle' | 'recording' | 'thinking';

// Nói AI: nói, gõ hoặc chụp hóa đơn. AI chỉ điền sẵn, người dùng xem lại rồi mới lưu
@Component({
  imports: [BillForm, FormField, FormRoot, Icon, PhotoPicker, RouterLink],
  selector: 'app-assistant-main',
  styleUrl: './main.scss',
  templateUrl: './main.html',
})
export class Main {
  private readonly auth = inject(AuthService);
  private readonly drafts = inject(DraftStore);
  private readonly router = inject(Router);
  private readonly assistantService = inject(AssistantService);

  protected readonly text = VI.assistant;
  protected readonly common = VI.common;
  protected readonly examples: readonly { icon: IconName; title: string; text: string }[] =
    VI.assistant.examples;
  protected readonly options = this.assistantService.getOptions();
  protected readonly data = computed(() =>
    this.options.hasValue() ? this.options.value() : undefined,
  );
  protected readonly loadError = computed(() => {
    const error = this.options.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  protected readonly step = signal<Step>('idle');
  protected readonly error = signal<string | undefined>(undefined);
  // AI nghe được gì mà chưa hiểu cần làm gì
  protected readonly unclear = signal<string | undefined>(undefined);
  protected readonly bill = signal<BillAnswer | undefined>(undefined);
  protected readonly isBillSaved = signal(false);

  private readonly typed = signal({ text: '' });
  protected readonly textForm = form(this.typed, (path) => maxLength(path.text, 1000), {
    submission: { action: async () => this.sendText() },
  });

  private recorder: Recorder | undefined;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private isLeft = false;

  constructor() {
    // Rời màn hình thì tắt micro
    inject(DestroyRef).onDestroy(() => {
      this.isLeft = true;
      clearTimeout(this.timer);
      this.recorder?.release();
    });
  }

  protected async toggleRecording(): Promise<void> {
    if (this.step() === 'recording') return this.finishRecording();
    this.reset();
    try {
      const recorder = await Recorder.start();
      // Rời màn hình trong lúc điện thoại đang hỏi quyền micro
      if (this.isLeft) return recorder.release();
      this.recorder = recorder;
      this.step.set('recording');
      this.timer = setTimeout(() => void this.finishRecording(), MAX_RECORDING_MS);
    } catch {
      this.error.set(this.text.noMicrophone);
    }
  }

  protected readBill(photo: ShrunkPhoto): Promise<void> {
    this.reset();
    return this.ask(null, photo);
  }

  protected discardBill(): void {
    this.bill.set(undefined);
  }

  protected finishBill(): void {
    this.bill.set(undefined);
    this.isBillSaved.set(true);
  }

  private async sendText(): Promise<void> {
    if (!this.typed().text.trim()) return;
    this.reset();
    await this.ask(null, null);
  }

  private async finishRecording(): Promise<void> {
    clearTimeout(this.timer);
    const recorder = this.recorder;
    this.recorder = undefined;
    if (!recorder) return;
    this.step.set('thinking');
    let audio: string;
    try {
      audio = await recorder.stop();
    } catch {
      this.step.set('idle');
      this.error.set(this.text.noMicrophone);
      return;
    }
    await this.ask(audio, null);
  }

  private async ask(audio: string | null, photo: ShrunkPhoto | null): Promise<void> {
    // Bước 1: Hỏi AI, kèm chữ đang gõ nếu có
    this.step.set('thinking');
    try {
      const answer = await this.assistantService.ask({
        text: this.typed().text.trim(),
        audio,
        photo: photo?.photo ?? null,
      });
      if (this.isLeft) return;
      // Bước 2: Mở đúng form với các ô đã điền
      switch (answer.kind) {
        case 'task':
          await this.openTask(answer);
          break;
        case 'incident':
          await this.openIncident(answer, photo);
          break;
        case 'bill':
          this.bill.set(answer);
          break;
        case 'unclear':
          this.unclear.set(answer.heard);
      }
    } catch (error) {
      this.error.set(apiErrorMessage(error));
    } finally {
      this.step.set('idle');
    }
  }

  // Ô AI không nghe rõ thì để trống, ngày thì lấy hôm nay
  private async openTask(answer: TaskAnswer): Promise<void> {
    if (!this.auth.can('labor.attendance', 'create')) {
      this.error.set(this.text.noTaskPermission);
      return;
    }
    const startDate = answer.startDate ?? vnToday();
    this.drafts.putTask({
      heard: answer.heard,
      taskName: answer.taskName,
      taskKind: answer.taskKind ?? '',
      plotId: answer.plotId ?? '',
      startDate,
      endDate: answer.endDate ?? startDate,
      workerNames: answer.workerNames,
      note: answer.note,
      supplies: answer.supplies.map(({ supplyId, quantity }) => ({
        supplyId,
        quantity: quantity ?? '',
      })),
    });
    await this.router.navigateByUrl('/labor/attendance/process');
  }

  private async openIncident(answer: IncidentAnswer, photo: ShrunkPhoto | null): Promise<void> {
    if (!this.auth.can('incidents.reports', 'create')) {
      this.error.set(this.text.noIncidentPermission);
      return;
    }
    const { heard, description, plotId } = answer;
    this.drafts.putIncident({ heard, description, plotId: plotId ?? '', photo });
    await this.router.navigateByUrl('/incidents/reports/process');
  }

  private reset(): void {
    this.error.set(undefined);
    this.unclear.set(undefined);
    this.isBillSaved.set(false);
  }
}
