import { Component, inject } from '@angular/core';

import { VI } from '../i18n/vi';
import { MapStyle, MapStyleService } from './map-style.service';

// Chọn nền bản đồ vườn: ảnh vệ tinh hoặc hình vẽ
@Component({
  selector: 'app-map-style',
  styleUrl: './map-style.scss',
  templateUrl: './map-style.html',
})
export class MapStylePicker {
  protected readonly service = inject(MapStyleService);
  protected readonly text = VI.mapStyle;
  protected readonly styles: readonly MapStyle[] = ['satellite', 'drawing'];
}
