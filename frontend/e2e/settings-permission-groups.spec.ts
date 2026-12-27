import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

import { ADMIN, mockSession } from './session';

const USERS = [
  { id: 'a', phone: '0911111111', fullName: 'Tổ trưởng A', isActive: true, groups: [] },
  { id: 'b', phone: '0922222222', fullName: 'Tổ trưởng B', isActive: true, groups: ['Tổ trưởng'] },
];

test('tạo nhóm quyền: chọn người, tick quyền, lưu kèm x-screen-code', async ({ page }) => {
  await mockSession(page);
  await page.route('**/api/settings/users?*', (route) => route.fulfill({ json: USERS }));
  await page.route('**/api/settings/permission-groups/screens', (route) =>
    route.fulfill({
      json: [
        { code: 'farm.plots', actions: ['view', 'create', 'update', 'delete'] },
        { code: 'weather.forecast', actions: ['view'] },
      ],
    }),
  );
  await page.route(/permission-groups(\?.*)?$/, (route) =>
    route.request().method() === 'POST'
      ? route.fulfill({ status: 201, json: {} })
      : route.fallback(),
  );
  await page.route('**/api/settings/permission-groups?*', (route) => route.fulfill({ json: [] }));
  await page.goto('/settings/permission-groups/process');

  await page.getByLabel('Tên nhóm').fill('Tổ trưởng');
  await page.getByLabel('Tổ trưởng A').check();
  await page.getByLabel('Đồi canh tác: đồi và lô: Sửa').check();
  await expect(page.getByLabel('Đồi canh tác: đồi và lô: Xem')).toBeChecked();
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow).toBe(0);

  const saving = page.waitForRequest((request) => request.method() === 'POST');
  await page.getByRole('button', { name: 'Lưu' }).click();
  const request = await saving;
  expect(request.headers()['x-screen-code']).toBe('settings.permission-groups');
  expect(request.postDataJSON()).toEqual({
    name: 'Tổ trưởng',
    userIds: ['a'],
    permissions: { 'farm.plots': { view: true, create: false, update: true, delete: false } },
  });
  await expect(page).toHaveURL('/settings/permission-groups/get-list');
});

test('chỉ có quyền Xem thì không có nút thêm và không mở được trang thêm', async ({ page }) => {
  const viewOnly = { view: true, create: false, update: false, delete: false };
  await mockSession(page, { ...ADMIN, permissions: { 'settings.users': viewOnly } });
  await page.route('**/api/settings/users?*', (route) => route.fulfill({ json: USERS }));

  await page.goto('/settings/users/get-list');
  await expect(page.getByText('Tổ trưởng A')).toBeVisible();
  await expect(page.getByRole('link', { name: 'Thêm người dùng' })).toHaveCount(0);
  await expect(page.getByRole('link', { name: 'Tổ trưởng A' })).toHaveCount(0);

  await page.goto('/settings/users/process');
  await expect(page).toHaveURL('/settings/menu/main');
});
