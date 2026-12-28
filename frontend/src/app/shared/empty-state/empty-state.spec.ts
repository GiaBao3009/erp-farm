import { TestBed } from '@angular/core/testing';

import { EmptyState } from './empty-state';

describe('EmptyState', () => {
  it('hiện tiêu đề và mô tả', async () => {
    const fixture = TestBed.createComponent(EmptyState);
    fixture.componentRef.setInput('icon', 'farm');
    fixture.componentRef.setInput('title', 'Chưa có đồi');
    fixture.componentRef.setInput('description', 'Mô tả');
    await fixture.whenStable();

    const element = fixture.nativeElement as HTMLElement;
    expect(element.querySelector('h2')?.textContent).toContain('Chưa có đồi');
    expect(element.querySelector('p')?.textContent).toContain('Mô tả');
  });
});
