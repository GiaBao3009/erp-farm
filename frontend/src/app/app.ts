import { Component, inject } from '@angular/core';
import { RouterOutlet } from '@angular/router';

import { TextSizeService } from '~/shared/text-size/text-size.service';

@Component({
  imports: [RouterOutlet],
  selector: 'app-root',
  styleUrl: './app.scss',
  templateUrl: './app.html',
})
export class App {
  constructor() {
    // Đặt cỡ chữ đã chọn trước khi vẽ màn hình đầu tiên
    inject(TextSizeService);
  }
}
