import { Component, computed, input } from '@angular/core';

import { skyScene } from './sky';

// Nền đầu trang Tổng quan trên điện thoại: trời, đồi, cây. Mặt trời, mây, mưa theo thời tiết thật
@Component({
  selector: 'app-dashboard-sky-scene',
  styleUrl: './sky-scene.scss',
  templateUrl: './sky-scene.html',
})
export class SkyScene {
  // Mã trời của MET Norway, trống là chưa có thời tiết
  readonly symbol = input.required<string | undefined>();

  protected readonly scene = computed(() => skyScene(this.symbol()));
  // Ba cây trên đồi: dời tới đâu, to nhỏ
  protected readonly trees = [
    'translate(338 38) scale(0.75)',
    'translate(356 37) scale(0.95)',
    'translate(375 38) scale(0.8)',
  ];
}
