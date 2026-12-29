import { Component, input } from '@angular/core';

import { VI } from '~/shared/i18n/vi';
import { VndPipe } from '~/shared/vnd-pipe';

import { CapitalSummary } from '../../ledger.type';

// Hai khối cạnh nhau: ai góp bao nhiêu, còn nợ ai bao nhiêu
@Component({
  imports: [VndPipe],
  selector: 'app-ledger-parties',
  styleUrl: './parties.scss',
  templateUrl: './parties.html',
})
export class Parties {
  readonly members = input.required<CapitalSummary['members']>();
  readonly lenders = input.required<CapitalSummary['lenders']>();
  // Vườn còn nợ tiền trả hộ của ai
  readonly debts = input.required<CapitalSummary['memberDebts']>();

  protected readonly text = VI.capital;
}
