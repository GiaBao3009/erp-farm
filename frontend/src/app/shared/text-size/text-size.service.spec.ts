import { TestBed } from '@angular/core/testing';

import { TextSizeService } from './text-size.service';

describe('TextSizeService', () => {
  const root = document.documentElement;

  afterEach(() => {
    localStorage.clear();
    root.style.fontSize = '';
  });

  it('mặc định là Vừa, đổi cỡ thì nhớ cho lần mở sau', () => {
    localStorage.clear();
    const service = TestBed.inject(TextSizeService);
    expect(service.size()).toBe('medium');
    expect(root.style.fontSize).toBe('');

    service.set('large');
    expect(root.style.fontSize).toBe('115%');

    TestBed.resetTestingModule();
    root.style.fontSize = '';
    expect(TestBed.inject(TextSizeService).size()).toBe('large');
    expect(root.style.fontSize).toBe('115%');
  });

  it('giá trị lạ trong máy thì về Vừa', () => {
    localStorage.setItem('text-size', 'khac');
    expect(TestBed.inject(TextSizeService).size()).toBe('medium');
  });
});
