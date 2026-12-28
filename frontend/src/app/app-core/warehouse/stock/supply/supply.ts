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
import { PEST_CODES, PestCode, supplyPhotoUrl } from '~/shared/farm-work';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { DECIMAL_PATTERN, decimalInputText, parseDecimal } from '~/shared/number-input';
import { Photo } from '~/shared/photo/photo';
import { PhotoPicker } from '~/shared/photo-picker/photo-picker';
import { jpegUrl, ShrunkPhoto } from '~/shared/shrink-photo';
import { submission } from '~/shared/submission';

import { StockService } from '../stock.service';
import { MoaIngredient, SUPPLY_CATEGORIES, SupplyCategory } from '../stock.type';

const LIST_URL = '/warehouse/stock/get-list';
// "IRAC 4A, FRAC M03": trùng cách kiểm tra của máy chủ
const GROUPS_PATTERN = /^\s*((IRAC|FRAC) [0-9A-Z]+\s*(,\s*|$))*$/i;

interface SupplyForm {
  name: string;
  category: SupplyCategory;
  unit: string;
  minQuantity: string;
  quarantineDays: number | null;
  isActive: boolean;
  activeIngredients: string;
  // Các nhóm cách nhau dấu phẩy
  moaGroups: string;
}

// Thêm, sửa vật tư
@Component({
  imports: [DeleteBox, FieldError, FormField, FormRoot, Photo, PhotoPicker, RouterLink],
  selector: 'app-stock-supply',
  styleUrl: './supply.scss',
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
        activeIngredients: supply?.activeIngredients ?? '',
        moaGroups: supply?.moaGroups.join(', ') ?? '',
      };
    }),
    (path) => {
      required(path.name, { message: VI.common.required });
      required(path.unit, { message: VI.common.required });
      hidden(path.quarantineDays, {
        when: ({ valueOf }) => valueOf(path.category) !== 'pesticide',
      });
      pattern(path.moaGroups, GROUPS_PATTERN, { message: VI.warehouse.supply.groupsInvalid });
      min(path.quarantineDays, 1, { message: VI.warehouse.supply.quarantineInvalid });
      max(path.quarantineDays, 365, { message: VI.warehouse.supply.quarantineInvalid });
      pattern(path.minQuantity, DECIMAL_PATTERN, { message: VI.common.quantityInvalid });
    },
    submission(this.serverError, () => this.save()),
  );

  // Chỉ thuốc mới có hoạt chất, trị gì, nhóm
  protected readonly isPesticide = computed(
    () => this.supplyForm.category().value() === 'pesticide',
  );
  protected readonly pestCodes = PEST_CODES;
  protected readonly pestNames = VI.pestNames;
  protected readonly pests = linkedSignal<PestCode[]>(() => this.saved()?.pests ?? []);

  // undefined là giữ ảnh cũ, chuỗi trống là bỏ ảnh
  protected readonly newPhoto = signal<string | undefined>(undefined);
  protected readonly newPhotoUrl = computed(() => {
    const photo = this.newPhoto();
    return photo ? jpegUrl(photo) : undefined;
  });
  protected readonly savedPhotoUrl = computed(() => {
    const supply = this.saved();
    return supply && this.newPhoto() === undefined
      ? supplyPhotoUrl(supply.id, supply.photoAt)
      : null;
  });

  protected readonly isReadingLabel = signal(false);
  protected readonly labelError = signal<string | undefined>(undefined);
  protected readonly hasReadLabel = signal(false);
  private readonly moaIngredients = this.stockService.getMoaIngredients(this.isPesticide);

  protected togglePest(code: PestCode): void {
    this.pests.update((pests) =>
      pests.includes(code) ? pests.filter((pest) => pest !== code) : [...pests, code],
    );
  }

  // AI chỉ đọc chữ trên nhãn. Nhóm thuốc thì tra bảng, không để AI đoán
  protected async readLabel({ photo, thumbnail }: ShrunkPhoto): Promise<void> {
    // Bước 1: Gửi ảnh nhãn cho AI đọc
    this.isReadingLabel.set(true);
    this.labelError.set(undefined);
    try {
      const label = await this.stockService.readLabel(photo);
      // Bước 2: Điền vào form, ô nào AI không đọc được thì giữ nguyên
      const { name, activeIngredients, quarantineDays } = this.supplyForm;
      if (label.name) name().value.set(label.name);
      if (label.activeIngredients) activeIngredients().value.set(label.activeIngredients);
      if (label.quarantineDays) quarantineDays().value.set(label.quarantineDays);
      this.fillGroups();
      this.newPhoto.set(thumbnail);
      this.hasReadLabel.set(true);
    } catch (error) {
      this.labelError.set(apiErrorMessage(error));
    } finally {
      this.isReadingLabel.set(false);
    }
  }

  // Tra nhóm theo hoạt chất vừa ghi. Không có trong bảng thì giữ nhóm đang ghi
  protected fillGroups(): void {
    if (!this.moaIngredients.hasValue()) return;
    const groups = findGroups(
      this.supplyForm.activeIngredients().value(),
      this.moaIngredients.value(),
    );
    if (groups.length > 0) this.supplyForm.moaGroups().value.set(groups.join(', '));
  }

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
    const isPesticide = this.isPesticide();
    await this.stockService.saveSupply(this.id(), {
      ...value,
      minQuantity,
      quarantineDays: isPesticide ? value.quarantineDays : null,
      activeIngredients: isPesticide ? value.activeIngredients.trim() : '',
      pests: isPesticide ? this.pests() : [],
      moaGroups: isPesticide ? toGroups(value.moaGroups) : [],
      photo: this.newPhoto(),
    });
    // Bước 2: Về danh sách
    await this.router.navigateByUrl(LIST_URL);
  }
}

function toGroups(text: string): string[] {
  const groups = text
    .toUpperCase()
    .split(',')
    .map((group) => group.trim());
  return [...new Set(groups.filter(Boolean))];
}

// Nhóm của các hoạt chất có tên trong chuỗi, theo bảng của máy chủ
function findGroups(text: string, table: readonly MoaIngredient[]): string[] {
  const words = text.toLowerCase();
  const found = table.filter(({ name }) => words.includes(name.toLowerCase()));
  return [...new Set(found.map(({ moaGroup }) => moaGroup))];
}
