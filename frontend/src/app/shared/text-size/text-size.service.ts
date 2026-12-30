import { Service, signal } from '@angular/core';

export type TextSize = 'small' | 'medium' | 'large';

const KEY = 'text-size';

// Hy chốt 30/12/2026: Nhỏ 90%, Vừa 100%, Lớn 115%
const SCALES: Record<TextSize, string> = { small: '90%', medium: '', large: '115%' };

// Cỡ chữ của cả app, nhớ riêng trên từng máy. Mọi cỡ trong app tính theo rem nên chỉ cần đổi ở html
@Service()
export class TextSizeService {
  private readonly saved = signal<TextSize>(read());
  readonly size = this.saved.asReadonly();

  constructor() {
    apply(this.saved());
  }

  set(size: TextSize): void {
    localStorage.setItem(KEY, size);
    this.saved.set(size);
    apply(size);
  }
}

function read(): TextSize {
  const saved = localStorage.getItem(KEY);
  return saved === 'small' || saved === 'large' ? saved : 'medium';
}

function apply(size: TextSize): void {
  document.documentElement.style.fontSize = SCALES[size];
  // Chỗ nào không được phóng theo thì hỏi thuộc tính này
  document.documentElement.dataset['textSize'] = size;
}
