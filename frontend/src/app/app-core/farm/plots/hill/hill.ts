import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { form, FormField, FormRoot, pattern, required } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { DeleteBox } from '~/shared/delete-box/delete-box';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { DECIMAL_PATTERN, decimalInputText, parseDecimal } from '~/shared/number-input';
import { submission } from '~/shared/submission';

import { PlotsService } from '../plots.service';

const LIST_URL = '/farm/plots/get-list';

// Màn hình thêm, sửa đồi
@Component({
  imports: [DeleteBox, FieldError, FormField, FormRoot, RouterLink],
  selector: 'app-plots-hill',
  styleUrl: './hill.scss',
  templateUrl: './hill.html',
})
export class HillProcess {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);
  private readonly plotsService = inject(PlotsService);

  // Lấy từ URL: có id là sửa, không có là thêm mới
  readonly id = input<string>();

  protected readonly text = VI.farm;
  protected readonly common = VI.common;
  protected readonly hills = this.plotsService.getHills();
  protected readonly loadError = computed(() => {
    const error = this.hills.error();
    if (error) return apiErrorMessage(error);
    return this.id() && !this.hills.isLoading() && !this.savedHill()
      ? VI.common.notFound
      : undefined;
  });
  private readonly savedHill = computed(() =>
    this.hills.hasValue() ? this.hills.value().find((hill) => hill.id === this.id()) : undefined,
  );

  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly hillForm = form(
    linkedSignal(() => ({
      name: this.savedHill()?.name ?? '',
      areaHa: decimalInputText(this.savedHill()?.areaHa ?? null),
    })),
    (path) => {
      required(path.name, { message: VI.common.required });
      pattern(path.areaHa, DECIMAL_PATTERN, { message: VI.common.quantityInvalid });
    },
    submission(this.serverError, () => this.save()),
  );

  protected readonly canDelete = computed(
    () => !!this.id() && this.auth.can('farm.plots', 'delete'),
  );
  protected readonly deleteError = signal<string | undefined>(undefined);

  protected async deleteHill(): Promise<void> {
    const id = this.id();
    if (!id) return;
    try {
      await this.plotsService.deleteHill(id);
      await this.router.navigateByUrl(LIST_URL);
    } catch (error) {
      this.deleteError.set(apiErrorMessage(error));
    }
  }

  private async save(): Promise<void> {
    const { name, areaHa } = this.hillForm().value();
    // Bước 1: Lưu. Diện tích để trống nghĩa là chưa biết
    await this.plotsService.saveHill(this.id(), {
      name,
      areaHa: areaHa.trim() ? parseDecimal(areaHa) : null,
    });
    // Bước 2: Về danh sách
    await this.router.navigateByUrl(LIST_URL);
  }
}
