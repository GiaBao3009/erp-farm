import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import {
  form,
  FormField,
  FormRoot,
  max,
  min,
  pattern,
  required,
  validate,
} from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { DeleteBox } from '~/shared/delete-box/delete-box';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { DECIMAL_PATTERN, decimalInputText, parseDecimal } from '~/shared/number-input';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';

import { PlotsService } from '../plots.service';

const LIST_URL = '/farm/plots/get-list';
const MONTHS = Array.from({ length: 12 }, (_, index) => String(index + 1));

// Màn hình thêm, sửa đồi
@Component({
  imports: [DeleteBox, FieldError, FormField, FormRoot, RouterLink],
  selector: 'app-plots-process',
  styleUrl: './process.scss',
  templateUrl: './process.html',
})
export class Process {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);
  private readonly plotsService = inject(PlotsService);

  // Lấy từ URL: có id là sửa, không có là thêm mới
  readonly id = input<string>();

  protected readonly text = VI.farm;
  protected readonly common = VI.common;
  protected readonly months = MONTHS;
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
    linkedSignal(() => {
      const hill = this.savedHill();
      const plot = hill?.plots[0];
      return {
        name: hill?.name ?? '',
        areaHa: decimalInputText(hill?.areaHa ?? null),
        treeCount: plot?.treeCount ?? null,
        plantingYear: plot?.plantingYear ?? null,
        plantingMonth: String(plot?.plantingMonth ?? ''),
        isActive: plot?.isActive ?? true,
      };
    }),
    (path) => {
      required(path.name, { message: VI.common.required });
      pattern(path.areaHa, DECIMAL_PATTERN, { message: VI.common.quantityInvalid });
      min(path.treeCount, 0, { message: VI.farm.countInvalid });
      min(path.plantingYear, 1900, { message: VI.farm.yearInvalid });
      max(path.plantingYear, 2200, { message: VI.farm.yearInvalid });
      validate(path.plantingMonth, ({ value, valueOf }) =>
        plantingError(value(), valueOf(path.plantingYear)),
      );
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
    const value = this.hillForm().value();
    // Bước 1: Lưu. Diện tích để trống nghĩa là chưa biết
    await this.plotsService.saveHill(this.id(), {
      ...value,
      areaHa: value.areaHa.trim() ? parseDecimal(value.areaHa) : null,
      plantingMonth: value.plantingMonth ? Number(value.plantingMonth) : null,
    });
    // Bước 2: Về danh sách
    await this.router.navigateByUrl(LIST_URL);
  }
}

// Có tháng thì phải có năm, và không trồng ở tương lai
function plantingError(month: string, year: number | null) {
  if (!month) return undefined;
  if (year === null) return { kind: 'needYear', message: VI.farm.needYear };
  const planted = `${year}-${month.padStart(2, '0')}`;
  return planted > vnToday().slice(0, 7)
    ? { kind: 'future', message: VI.farm.plantedInFuture }
    : undefined;
}
