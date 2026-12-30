import { Component } from '@angular/core';

import { AdviceCard } from '../module/advice-card/advice-card';
import { LibraryHead } from '../module/library-head/library-head';
import { PREVENTION } from '../prevention.data';

// Phòng bệnh cho cả vườn
@Component({
  imports: [AdviceCard, LibraryHead],
  selector: 'app-library-prevention',
  styleUrl: './prevention.scss',
  templateUrl: './prevention.html',
})
export class Prevention {
  protected readonly cards = PREVENTION;
}
