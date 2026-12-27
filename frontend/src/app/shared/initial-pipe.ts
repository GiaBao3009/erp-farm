import { Pipe, PipeTransform } from '@angular/core';

// Chữ cái hiện trong ô cạnh tên. Tên Việt gọi bằng từ cuối: "Nguyễn Văn Tuấn" là "T"
@Pipe({ name: 'initial' })
export class InitialPipe implements PipeTransform {
  transform(name: string | undefined): string {
    const word = name?.trim().split(/\s+/).at(-1) ?? '';
    return word.charAt(0).toUpperCase();
  }
}
