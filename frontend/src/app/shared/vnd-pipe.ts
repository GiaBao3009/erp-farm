import { Pipe, PipeTransform } from '@angular/core';

const VND = new Intl.NumberFormat('vi-VN', { style: 'currency', currency: 'VND' });

// Hiện tiền: "6000000.00" thành "6.000.000 ₫".
@Pipe({ name: 'vnd' })
export class VndPipe implements PipeTransform {
  transform(value: string | number): string {
    return VND.format(Number(value));
  }
}
