import { Component, computed, inject, input, linkedSignal, output, signal } from '@angular/core';
import {
  applyEach,
  form,
  FormField,
  FormRoot,
  hidden,
  pattern,
  required,
} from '@angular/forms/signals';

import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import {
  DECIMAL_PATTERN,
  decimalInputText,
  MONEY_PATTERN,
  moneyInputText,
  parseDecimal,
  parseMoney,
} from '~/shared/number-input';
import { createRequestId } from '~/shared/request-id';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';
import { VndPipe } from '~/shared/vnd-pipe';

import { AssistantService } from '../../assistant.service';
import {
  BillAnswer,
  BillItemAnswer,
  BillItemInput,
  SUPPLY_CATEGORIES,
  SupplyCategory,
  SupplyOption,
} from '../../assistant.type';

interface BillItemForm {
  requestId: string;
  target: 'stock' | 'expense';
  name: string;
  // Trống là vật tư mới
  supplyId: string;
  category: SupplyCategory;
  quantity: string;
  unit: string;
  unitPrice: string;
  amount: string;
  // Thành tiền AI đọc trên hóa đơn, để đối chiếu
  billAmount: string | null;
}

// Xem lại hóa đơn AI vừa đọc. Phân thuốc vào Kho, đồ khác vào Chi phí, đổi được từng dòng
@Component({
  imports: [FieldError, FormField, FormRoot, VndPipe],
  selector: 'app-assistant-bill-form',
  styleUrl: './bill-form.scss',
  templateUrl: './bill-form.html',
})
export class BillForm {
  private readonly assistantService = inject(AssistantService);

  readonly bill = input.required<BillAnswer>();
  readonly supplies = input.required<readonly SupplyOption[]>();
  readonly saved = output<void>();
  readonly discarded = output<void>();

  protected readonly text = VI.assistant.bill;
  protected readonly categories = SUPPLY_CATEGORIES;
  protected readonly categoryNames = VI.warehouse.categories;
  protected readonly targets = ['stock', 'expense'] as const;

  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly billForm = form(
    linkedSignal(() => ({
      boughtOn: this.bill().boughtOn ?? vnToday(),
      items: this.bill().items.map(toItemForm),
    })),
    (path) => {
      required(path.boughtOn, { message: VI.common.required });
      applyEach(path.items, (item) => {
        // Vào Kho: vật tư, số lượng, đơn giá. Vào Chi phí: chỉ cần số tiền
        for (const field of [
          item.supplyId,
          item.category,
          item.quantity,
          item.unit,
          item.unitPrice,
        ]) {
          hidden(field, { when: ({ valueOf }) => valueOf(item.target) === 'expense' });
        }
        hidden(item.amount, { when: ({ valueOf }) => valueOf(item.target) === 'stock' });
        required(item.name, { message: VI.common.required });
        required(item.unit, { message: VI.common.required });
        required(item.quantity, { message: VI.common.required });
        pattern(item.quantity, DECIMAL_PATTERN, { message: VI.common.quantityInvalid });
        pattern(item.unitPrice, MONEY_PATTERN, { message: VI.common.moneyInvalid });
        required(item.amount, { message: VI.common.required });
        pattern(item.amount, MONEY_PATTERN, { message: VI.common.moneyInvalid });
      });
    },
    submission(this.serverError, () => this.save()),
  );

  private readonly amounts = computed(() => this.billForm.items().value().map(amountOf));
  // Dòng vào Kho mà số lượng x đơn giá khác thành tiền AI đọc được
  protected readonly differs = computed(() =>
    this.billForm
      .items()
      .value()
      .map(({ target, billAmount }, index) => {
        const amount = this.amounts()[index];
        return target === 'stock' && billAmount !== null && amount !== undefined
          ? Number(billAmount) !== amount
          : false;
      }),
  );
  // Có dòng chưa đủ số thì chưa cộng được
  protected readonly sum = computed(() =>
    this.amounts().reduce<number | undefined>(
      (sum, amount) => (sum === undefined || amount === undefined ? undefined : sum + amount),
      0,
    ),
  );
  protected readonly totalDiffers = computed(() => {
    const { total } = this.bill();
    const sum = this.sum();
    return total !== null && sum !== undefined && Number(total) !== sum;
  });

  // Chọn vật tư đã có thì lấy tên và đơn vị của Kho
  protected useSupply(index: number): void {
    const item = this.billForm.items[index];
    const supply = this.supplies().find(({ id }) => id === item.supplyId().value());
    if (!supply) return;
    item.name().value.set(supply.name);
    item.unit().value.set(supply.unit);
  }

  protected remove(index: number): void {
    this.billForm
      .items()
      .value.update((items) => items.filter((_, position) => position !== index));
  }

  private async save(): Promise<void> {
    const { boughtOn, items } = this.billForm().value();
    await this.assistantService.saveBill({ boughtOn, items: items.map(toInput) });
    this.saved.emit();
  }
}

// Hy chốt 28/12/2026: phân, thuốc vào Kho, còn lại vào Chi phí
function toItemForm(item: BillItemAnswer): BillItemForm {
  const isStock = item.category === 'fertilizer' || item.category === 'pesticide';
  return {
    requestId: createRequestId(),
    target: isStock ? 'stock' : 'expense',
    name: item.name,
    supplyId: item.supplyId ?? '',
    category: item.category,
    quantity: decimalInputText(item.quantity),
    unit: item.unit,
    unitPrice: moneyInputText(item.unitPrice),
    amount: moneyInputText(item.amount),
    billAmount: item.amount,
  };
}

// Tiền của một dòng để cộng lại, chưa đủ số hoặc gõ sai thì chưa có
function amountOf(item: BillItemForm): number | undefined {
  if (item.target === 'expense') {
    return MONEY_PATTERN.test(item.amount) ? Number(parseMoney(item.amount)) : undefined;
  }
  return MONEY_PATTERN.test(item.unitPrice) && DECIMAL_PATTERN.test(item.quantity)
    ? Math.round(Number(parseDecimal(item.quantity)) * Number(parseMoney(item.unitPrice)))
    : undefined;
}

function toInput(item: BillItemForm): BillItemInput {
  const { requestId, name } = item;
  if (item.target === 'expense') {
    return { target: 'expense', requestId, name, amount: parseMoney(item.amount) };
  }
  return {
    target: 'stock',
    requestId,
    name,
    supplyId: item.supplyId || null,
    category: item.category,
    unit: item.unit,
    quantity: parseDecimal(item.quantity),
    unitPrice: item.unitPrice.trim() ? parseMoney(item.unitPrice) : null,
  };
}
