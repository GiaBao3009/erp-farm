import { Component, computed, input, model } from '@angular/core';
import { FieldTree, FormField } from '@angular/forms/signals';

import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { createRequestId } from '~/shared/request-id';

import { SelectedWorker, WorkerOption } from '../../attendance.type';

const MAX_SHOWN = 40;

// Chọn nhiều người: bấm tên đã có, hoặc gõ tên mới rồi bấm Thêm
@Component({
  imports: [FieldError, FormField],
  selector: 'app-attendance-worker-picker',
  styleUrl: './worker-picker.scss',
  templateUrl: './worker-picker.html',
})
export class WorkerPicker {
  readonly workers = input.required<WorkerOption[]>();
  readonly selected = model.required<SelectedWorker[]>();
  // Có thì mỗi người một dòng kèm ô tiền khoán, không thì chỉ hiện tên
  readonly rows = input<FieldTree<SelectedWorker[]>>();
  // Tên đang gõ dở, form tự thêm khi bấm Lưu
  readonly text = model.required<string>();

  protected readonly label = VI.attendance;
  protected readonly suggestions = computed(() => {
    const search = searchText(this.text());
    return this.workers()
      .filter((worker) => !this.selected().some(({ workerId }) => workerId === worker.id))
      .filter((worker) => searchText(worker.name).includes(search))
      .slice(0, MAX_SHOWN);
  });

  protected addTyped(): void {
    this.selected.set(addByName(this.selected(), this.workers(), this.text()));
    this.text.set('');
  }

  protected addWorker(worker: WorkerOption): void {
    this.selected.set(addByName(this.selected(), this.workers(), worker.name));
    this.text.set('');
  }

  protected remove(worker: SelectedWorker): void {
    this.selected.set(this.selected().filter((item) => item !== worker));
  }
}

// Tên trùng (không phân biệt hoa thường) thì dùng lại thợ đã có, đã chọn rồi thì không thêm nữa
export function addByName(
  selected: readonly SelectedWorker[],
  workers: readonly WorkerOption[],
  text: string,
): SelectedWorker[] {
  const name = cleanName(text);
  const isSame = (other: string) => cleanName(other).toLowerCase() === name.toLowerCase();
  if (!name || selected.some((item) => isSame(item.workerName))) return [...selected];
  const worker = workers.find((item) => isSame(item.name));
  return [
    ...selected,
    {
      requestId: createRequestId(),
      workerId: worker?.id ?? null,
      workerName: worker?.name ?? name,
      amount: '',
    },
  ];
}

function cleanName(text: string): string {
  return text.normalize('NFC').trim().replace(/\s+/g, ' ');
}

// Bỏ dấu để gõ "tuan" vẫn tìm được "Tuấn"
function searchText(text: string): string {
  return cleanName(text).toLowerCase().replace(/đ/g, 'd').normalize('NFD').replace(/\p{M}/gu, '');
}
