import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import {
  form,
  FormField,
  FormRoot,
  hidden,
  max,
  min,
  pattern,
  required,
} from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { DeleteBox } from '~/shared/delete-box/delete-box';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { DECIMAL_PATTERN, decimalInputText, parseDecimal } from '~/shared/number-input';
import { submission } from '~/shared/submission';

import { StockService } from '../stock.service';
import { SUPPLY_CATEGORIES, SupplyCategory } from '../stock.type';

const LIST_URL = '/warehouse/stock/get-list';

interface SupplyForm {
  name: string;
  category: SupplyCategory;
  unit: string;
  minQuantity: string;
  quarantineDays: number | null;
  isActive: boolean;
}

// Thêm, sửa vật tư
@Component({
  imports: [DeleteBox, FieldError, FormField, FormRoot, RouterLink],
  selector: 'app-stock-supply',
  templateUrl: './supply.html',
})
export class SupplyProcess {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);
  private readonly stockService = inject(StockService);

  // Lấy từ URL: có id là sửa, không có là thêm mới
  readonly id = input<string>();

  protected readonly text = VI.warehouse.supply;
  protected readonly categoryText = VI.warehouse.categories;
  protected readonly common = VI.common;
  protected readonly categories = SUPPLY_CATEGORIES;
  protected readonly stock = this.stockService.getStock();
  private readonly saved = computed(() =>
    this.stock.hasValue()
      ? this.stock.value().supplies.find((supply) => supply.id === this.id())
      : undefined,
  );
  protected readonly loadError = computed(() => {
    const error = this.stock.error();
    if (error) return apiErrorMessage(error);
    return this.id() && this.stock.hasValue() && !this.saved() ? VI.common.notFound : undefined;
  });

  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly supplyForm = form(
    linkedSignal<SupplyForm>(() => {
      const supply = this.saved();
      return {
        name: supply?.name ?? '',
        category: supply?.category ?? 'fertilizer',
        unit: supply?.unit ?? '',
        minQuantity: decimalInputText(supply?.minQuantity ?? null),
        quarantineDays: supply?.quarantineDays ?? null,
        isActive: supply?.isActive ?? true,
      };
    }),
    (path) => {
      required(path.name, { message: VI.common.required });
      required(path.unit, { message: VI.common.required });
      hidden(path.quarantineDays, {
        when: ({ valueOf }) => valueOf(path.category) !== 'pesticide',
      });
      min(path.quarantineDays, 1, { message: VI.warehouse.supply.quarantineInvalid });
      max(path.quarantineDays, 365, { message: VI.warehouse.supply.quarantineInvalid });
      pattern(path.minQuantity, DECIMAL_PATTERN, { message: VI.common.quantityInvalid });
    },
    submission(this.serverError, () => this.save()),
  );

  protected readonly canDelete = computed(
    () => !!this.id() && this.auth.can('warehouse.stock', 'delete'),
  );
  protected readonly deleteError = signal<string | undefined>(undefined);

  protected async deleteSupply(): Promise<void> {
    const id = this.id();
    if (!id) return;
    try {
      await this.stockService.deleteSupply(id);
      await this.router.navigateByUrl(LIST_URL);
    } catch (error) {
      this.deleteError.set(apiErrorMessage(error));
    }
  }

  private async save(): Promise<void> {
    const value = this.supplyForm().value();
    // Bước 1: Lưu. Mức tối thiểu để trống nghĩa là không báo
    const minQuantity = value.minQuantity.trim() ? parseDecimal(value.minQuantity) : null;
    await this.stockService.saveSupply(this.id(), {
      ...value,
      minQuantity,
      quarantineDays: value.category === 'pesticide' ? value.quarantineDays : null,
    });
    // Bước 2: Về danh sách
    await this.router.navigateByUrl(LIST_URL);
  }
}
