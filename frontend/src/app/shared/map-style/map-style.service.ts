import { Service, signal } from '@angular/core';

export type MapStyle = 'satellite' | 'drawing';

const KEY = 'map-style';

// Kiểu nền của bản đồ vườn, nhớ riêng trên từng máy
@Service()
export class MapStyleService {
  private readonly saved = signal<MapStyle>(
    localStorage.getItem(KEY) === 'drawing' ? 'drawing' : 'satellite',
  );
  readonly style = this.saved.asReadonly();

  set(style: MapStyle): void {
    localStorage.setItem(KEY, style);
    this.saved.set(style);
  }
}
