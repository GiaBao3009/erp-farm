import { DatePipe } from '@angular/common';
import { Component, computed, inject, signal } from '@angular/core';
import { Router, RouterLink } from '@angular/router';

import { apiErrorMessage } from '~/shared/api-error';
import { fileBase64 } from '~/shared/file-base64';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { moneySourceText } from '~/shared/money-source/money-source';
import { VndPipe } from '~/shared/vnd-pipe';

import { LedgerService } from '../ledger.service';
import { ImportPreview, ImportRow, ImportStatus } from '../ledger.type';

// BE nhận tối đa cỡ này
const MAX_FILE_SIZE = 5_000_000;
// Dòng cần xem lại đứng trước
const GROUPS: readonly ImportStatus[] = ['error', 'similar', 'new'];

// Nạp sổ Excel hằng tháng: chọn file, xem từng dòng, chọn dòng rồi mới lưu
@Component({
  imports: [DatePipe, Icon, RouterLink, VndPipe],
  selector: 'app-ledger-import',
  styleUrl: './import.scss',
  templateUrl: './import.html',
})
export class ImportBook {
  private readonly router = inject(Router);
  private readonly ledgerService = inject(LedgerService);
  private file = '';

  protected readonly text = VI.capital.import;
  protected readonly common = VI.common;
  protected readonly fileName = signal('');
  protected readonly isBusy = signal(false);
  protected readonly error = signal<string | undefined>(undefined);
  protected readonly preview = signal<ImportPreview | undefined>(undefined);
  // Số dòng trong Excel được chọn để ghi
  protected readonly chosen = signal<ReadonlySet<number>>(new Set());

  protected readonly groups = computed(() =>
    GROUPS.map((status) => ({
      status,
      rows: (this.preview()?.rows ?? [])
        .filter((row) => row.status === status)
        .map((row) => ({
          ...row,
          title: [row.kind, row.party].filter(Boolean).join(': '),
          detail: [moneySourceText(row), row.note].filter(Boolean).join(' · '),
        })),
    })).filter(({ rows }) => rows.length > 0),
  );

  protected async read(input: HTMLInputElement): Promise<void> {
    const file = input.files?.[0];
    // Chọn lại đúng file đó sau khi sửa vẫn chạy
    input.value = '';
    if (!file || this.isBusy()) return;
    this.preview.set(undefined);
    this.error.set(undefined);
    this.fileName.set(file.name);
    if (file.size > MAX_FILE_SIZE) {
      this.error.set(this.text.tooBig);
      return;
    }
    this.isBusy.set(true);
    try {
      // Bước 1: Gửi file để máy chủ đọc và đối chiếu
      this.file = await fileBase64(file);
      const preview = await this.ledgerService.previewImport(this.file);
      // Bước 2: Chọn sẵn dòng mới. Dòng giống khoản đã ghi thì để người dùng tự chọn
      this.chosen.set(new Set(rowsOf(preview.rows, 'new')));
      this.preview.set(preview);
    } catch (error) {
      this.error.set(apiErrorMessage(error));
    } finally {
      this.isBusy.set(false);
    }
  }

  protected toggle(row: number): void {
    this.chosen.update((chosen) => {
      const next = new Set(chosen);
      if (!next.delete(row)) next.add(row);
      return next;
    });
  }

  protected async save(): Promise<void> {
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.error.set(undefined);
    try {
      await this.ledgerService.saveImport(this.file, [...this.chosen()]);
      await this.router.navigateByUrl('/capital/ledger/get-list');
    } catch (error) {
      this.error.set(apiErrorMessage(error));
    } finally {
      this.isBusy.set(false);
    }
  }
}

function rowsOf(rows: readonly ImportRow[], status: ImportStatus): number[] {
  return rows.filter((row) => row.status === status).map(({ row }) => row);
}
