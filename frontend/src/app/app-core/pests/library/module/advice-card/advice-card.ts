import { Component, input } from '@angular/core';

import { AdviceCard as Card } from '../../library.type';
import { SourceLinks } from '../source-links/source-links';

// Một thẻ lời khuyên, có nguồn ở dưới
@Component({
  imports: [SourceLinks],
  selector: 'app-advice-card',
  styleUrl: './advice-card.scss',
  templateUrl: './advice-card.html',
})
export class AdviceCard {
  readonly card = input.required<Card>();
}
