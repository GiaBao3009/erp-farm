import { Component, input, output, signal } from '@angular/core';

import { VI } from '../i18n/vi';

// Nút xóa, bấm vào thì hỏi lại rồi mới xóa.
@Component({
  selector: 'app-delete-box',
  styleUrl: './delete-box.scss',
  templateUrl: './delete-box.html',
})
export class DeleteBox {
  readonly label = input.required<string>();
  readonly question = input.required<string>();
  readonly error = input<string>();
  readonly confirmed = output<void>();

  protected readonly common = VI.common;
  protected readonly isConfirming = signal(false);
}
