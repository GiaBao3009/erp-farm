import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { form, FormField, FormRoot, maxLength } from '@angular/forms/signals';
import { Router } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { DraftStore } from '~/shared/draft-store';
import { VI } from '~/shared/i18n/vi';
import { shortDate, vnToday } from '~/shared/vn-time';

import { basisText, hillRow, HillRow } from '../../advice.view';
import { GuidesService } from '../../guides.service';
import { Advice } from '../../guides.type';

// Hỏi AI trong Cẩm nang. AI chỉ gợi ý, bấm Giao việc thì mở phiếu điền sẵn, người dùng bấm Lưu
@Component({
  imports: [FormField, FormRoot],
  selector: 'app-guides-ask-box',
  styleUrl: './ask-box.scss',
  templateUrl: './ask-box.html',
})
export class AskBox {
  private readonly auth = inject(AuthService);
  private readonly drafts = inject(DraftStore);
  private readonly router = inject(Router);
  private readonly guidesService = inject(GuidesService);

  // Bấm thông báo ở nút chuông thì mở sẵn gợi ý tuần này
  readonly opensWeekly = input(false);

  protected readonly text = VI.guides.advice;
  private readonly options = this.guidesService.getAdviceOptions();
  private readonly data = computed(() =>
    this.options.hasValue() ? this.options.value() : undefined,
  );
  protected readonly loadError = computed(() => {
    const error = this.options.error();
    return error ? apiErrorMessage(error) : undefined;
  });
  protected readonly isOff = computed(() => this.data()?.isEnabled === false);
  protected readonly weekly = computed(() => this.data()?.weekly ?? undefined);

  // "Gợi ý sáng thứ Hai 28/12"
  protected readonly weeklyText = computed(() => {
    const askedOn = this.weekly()?.askedOn;
    return askedOn ? `${this.text.weekly} ${shortDate(askedOn)}` : '';
  });

  protected readonly isAsking = signal(false);
  protected readonly error = signal<string | undefined>(undefined);
  protected readonly canAsk = computed(() => !!this.data()?.isEnabled && !this.isAsking());
  protected readonly shown = linkedSignal<Advice | undefined>(() =>
    this.opensWeekly() ? this.weekly() : undefined,
  );
  protected readonly rows = computed(() => (this.shown()?.hills ?? []).map(hillRow));
  protected readonly basis = computed(() => {
    const advice = this.shown();
    return advice ? basisText(advice) : '';
  });
  protected readonly canAssign = computed(() => this.auth.can('labor.attendance', 'create'));

  private readonly typed = signal({ question: '' });
  protected readonly askForm = form(this.typed, (path) => maxLength(path.question, 300), {
    submission: { action: async () => this.ask(this.typed().question.trim()) },
  });

  protected async ask(question: string): Promise<void> {
    // Bước 1: Chưa gõ gì thì nhắc, không gọi AI
    if (!this.canAsk()) return;
    this.error.set(undefined);
    if (!question) {
      this.error.set(this.text.empty);
      return;
    }
    // Bước 2: Hỏi AI. Hỏi không được thì giữ câu đang gõ để bấm lại
    this.shown.set(undefined);
    this.isAsking.set(true);
    try {
      this.shown.set(await this.guidesService.askAdvice(question));
      this.typed.set({ question: '' });
    } catch (error) {
      this.error.set(apiErrorMessage(error));
    } finally {
      this.isAsking.set(false);
    }
  }

  // Ngày nào AI không ghi thì lấy hôm nay. Gợi ý từ đầu tuần có thể đã qua ngày bắt đầu
  protected async assign(hill: HillRow): Promise<void> {
    const today = vnToday();
    const startDate = hill.startDate && hill.startDate > today ? hill.startDate : today;
    const endDate = hill.endDate && hill.endDate > startDate ? hill.endDate : startDate;
    this.drafts.putTask({
      heard: this.shown()?.question ?? '',
      taskName: hill.taskName,
      taskKind: hill.taskKind ?? '',
      plotId: hill.plotId ?? '',
      startDate,
      endDate,
      workerNames: [],
      note: '',
      supplies: [],
    });
    await this.router.navigateByUrl('/labor/attendance/process');
  }
}
