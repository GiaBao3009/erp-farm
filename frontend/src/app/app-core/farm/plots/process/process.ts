import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { form, FormField, FormRoot, max, min, pattern, required } from '@angular/forms/signals';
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

// Màn hình thêm, sửa lô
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
  protected readonly hills = this.plotsService.getHills();
  protected readonly loadError = computed(() => {
    const error = this.hills.error();
    if (error) return apiErrorMessage(error);
    return this.id() && !this.hills.isLoading() && !this.savedPlot()
      ? VI.common.notFound
      : undefined;
  });
  private readonly savedPlot = computed(() =>
    this.hills.hasValue()
      ? this.hills
          .value()
          .flatMap((hill) => hill.plots)
          .find((plot) => plot.id === this.id())
      : undefined,
  );

  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly plotForm = form(
    linkedSignal(() => {
      const plot = this.savedPlot();
      return {
        hillId: plot?.hillId ?? '',
        name: plot?.name ?? '',
        areaHa: decimalInputText(plot?.areaHa ?? null),
        treeCount: plot?.treeCount ?? null,
        plantingYear: plot?.plantingYear ?? null,
        isActive: plot?.isActive ?? true,
      };
    }),
    (path) => {
      required(path.hillId, { message: VI.common.required });
      required(path.name, { message: VI.common.required });
      pattern(path.areaHa, DECIMAL_PATTERN, { message: VI.common.quantityInvalid });
      min(path.treeCount, 0, { message: VI.farm.countInvalid });
      min(path.plantingYear, 1900, { message: VI.farm.yearInvalid });
      max(path.plantingYear, 2200, { message: VI.farm.yearInvalid });
    },
    submission(this.serverError, () => this.save()),
  );

  protected readonly canDelete = computed(
    () => !!this.id() && this.auth.can('farm.plots', 'delete'),
  );
  protected readonly deleteError = signal<string | undefined>(undefined);

  protected async deletePlot(): Promise<void> {
    const id = this.id();
    if (!id) return;
    try {
      await this.plotsService.deletePlot(id);
      await this.router.navigateByUrl(LIST_URL);
    } catch (error) {
      this.deleteError.set(apiErrorMessage(error));
    }
  }

  private async save(): Promise<void> {
    const value = this.plotForm().value();
    // Bước 1: Lưu. Diện tích để trống nghĩa là chưa biết
    const areaHa = value.areaHa.trim() ? parseDecimal(value.areaHa) : null;
    await this.plotsService.savePlot(this.id(), { ...value, areaHa });
    // Bước 2: Về danh sách
    await this.router.navigateByUrl(LIST_URL);
  }
}
