import { Pipe, PipeTransform } from '@angular/core';

const QUANTITY = new Intl.NumberFormat('vi-VN', { maximumFractionDigits: 3 });

// "0.350" thành "0,35", dùng khi ghép chữ trong file .ts
export function formatQuantity(value: string | number): string {
  return QUANTITY.format(Number(value));
}

// Hiện khối lượng, diện tích: "0.350" thành "0,35".
@Pipe({ name: 'quantity' })
export class QuantityPipe implements PipeTransform {
  transform(value: string | number): string {
    return formatQuantity(value);
  }
}
