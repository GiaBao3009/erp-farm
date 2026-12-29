import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { form, FormField, FormRoot, pattern, required, validate } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { DeleteBox } from '~/shared/delete-box/delete-box';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { MONEY_PATTERN, moneyInputText, parseMoney } from '~/shared/number-input';
import { createRequestId } from '~/shared/request-id';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';

import { PayablesService } from '../payables.service';
import { NEW_PAYABLE_KINDS, Payable, PayableKind } from '../payables.type';

const LIST_URL = '/capital/payables/get-list';

interface PayableForm {
  kind: PayableKind | '';
  party: string;
  amount: string;
  incurredOn: string;
  dueOn: string;
  note: string;
}

// Ghi một khoản còn phải trả, sửa hoặc xóa khoản đã ghi
@Component({
  imports: [DeleteBox, FieldError, FormField, FormRoot, RouterLink],
  selector: 'app-payables-process',
  templateUrl: './process.html',
})
export class Process {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);
  private readonly payablesService = inject(PayablesService);
  // Gửi lại sau khi mất sóng thì dùng cùng mã, máy chủ không ghi thêm
  private readonly requestId = createRequestId();

  // Lấy từ URL, trống là ghi khoản mới
  readonly id = input<string>();

  protected readonly text = VI.payables;
  protected readonly common = VI.common;
  protected readonly payables = this.payablesService.getPayables();
  private readonly saved = computed(() =>
    this.payables.hasValue()
      ? this.payables.value().items.find(({ id }) => id === this.id())
      : undefined,
  );
  protected readonly loadError = computed(() => {
    const error = this.payables.error();
    if (error) return apiErrorMessage(error);
    const isMissing = this.id() && this.payables.hasValue() && !this.saved();
    return isMissing ? this.common.notFound : undefined;
  });
  // Vật tư mua chịu: loại, số tiền, ngày lấy từ phiếu nhập kho nên không sửa ở đây
  protected readonly isSupply = computed(() => this.saved()?.kind === 'supply');
  protected readonly kinds = computed<readonly PayableKind[]>(() =>
    this.isSupply() ? ['supply'] : NEW_PAYABLE_KINDS,
  );
  protected readonly canDelete = computed(
    () => !!this.saved() && !this.isSupply() && this.auth.can('capital.payables', 'delete'),
  );

  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly deleteError = signal<string | undefined>(undefined);
  protected readonly payableForm = form(
    linkedSignal<PayableForm>(() => toForm(this.saved())),
    (path) => {
      required(path.kind, { message: VI.common.required });
      required(path.party, { message: VI.common.required });
      required(path.amount, { message: VI.common.required });
      pattern(path.amount, MONEY_PATTERN, { message: VI.common.moneyInvalid });
      required(path.incurredOn, { message: VI.common.required });
      validate(path.dueOn, ({ value, valueOf }) =>
        value() && value() < valueOf(path.incurredOn)
          ? { kind: 'early', message: VI.payables.dueInvalid }
          : undefined,
      );
    },
    submission(this.serverError, () => this.save()),
  );

  private async save(): Promise<void> {
    const { kind, ...value } = this.payableForm().value();
    if (!kind) return;
    const id = this.id();
    const payable = {
      ...value,
      kind,
      requestId: this.requestId,
      amount: parseMoney(value.amount),
      dueOn: value.dueOn || null,
    };
    // Bước 1: Lưu
    if (id) await this.payablesService.update(id, payable);
    else await this.payablesService.create(payable);
    // Bước 2: Về danh sách
    await this.router.navigateByUrl(LIST_URL);
  }

  protected async remove(): Promise<void> {
    const id = this.id();
    if (!id) return;
    this.deleteError.set(undefined);
    try {
      await this.payablesService.remove(id);
      await this.router.navigateByUrl(LIST_URL);
    } catch (error) {
      this.deleteError.set(apiErrorMessage(error));
    }
  }
}

function toForm(payable: Payable | undefined): PayableForm {
  return {
    kind: payable?.kind ?? '',
    party: payable?.party ?? '',
    amount: moneyInputText(payable?.amount ?? null),
    incurredOn: payable?.incurredOn ?? vnToday(),
    dueOn: payable?.dueOn ?? '',
    note: payable?.note ?? '',
  };
}
