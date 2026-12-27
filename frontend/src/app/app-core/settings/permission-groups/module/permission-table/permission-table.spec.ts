import { TestBed } from '@angular/core/testing';

import { PermissionTable } from './permission-table';

describe('PermissionTable', () => {
  async function render(permissions = {}) {
    const fixture = TestBed.createComponent(PermissionTable);
    fixture.componentRef.setInput('screens', [
      { code: 'farm.plots', actions: ['view', 'create', 'update', 'delete'] },
      { code: 'weather.forecast', actions: ['view'] },
    ]);
    fixture.componentRef.setInput('permissions', permissions);
    await fixture.whenStable();
    const boxes = [
      ...(fixture.nativeElement as HTMLElement).querySelectorAll<HTMLInputElement>('input'),
    ];
    return { fixture, boxes, rights: () => fixture.componentInstance.permissions()['farm.plots'] };
  }

  it('màn hình chỉ xem thì chỉ có 1 ô tick', async () => {
    expect((await render()).boxes.length).toBe(4 + 1);
  });

  it('tick Sửa thì tự có Xem', async () => {
    const { boxes, rights } = await render();
    boxes[2].click();

    expect(rights()).toEqual({ view: true, create: false, update: true, delete: false });
  });

  it('bỏ Xem thì mất cả Thêm, Sửa, Xóa', async () => {
    const all = { view: true, create: true, update: true, delete: true };
    const { fixture, boxes, rights } = await render({ 'farm.plots': all });
    boxes[0].click();
    await fixture.whenStable();

    expect(rights()).toEqual({ view: false, create: false, update: false, delete: false });
    expect(boxes.some((box) => box.checked)).toBe(false);
  });
});
