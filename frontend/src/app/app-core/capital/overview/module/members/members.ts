import { Component, input } from '@angular/core';

import { CapitalSummary } from '~/shared/capital/capital.type';
import { VI } from '~/shared/i18n/vi';
import { VndPipe } from '~/shared/vnd-pipe';

// Ai góp bao nhiêu
@Component({
  imports: [VndPipe],
  selector: 'app-capital-members',
  templateUrl: './members.html',
})
export class Members {
  readonly members = input.required<CapitalSummary['members']>();

  protected readonly text = VI.capital;
}
