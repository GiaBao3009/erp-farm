import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

import { horizontalOverflow, mockSession } from './session';

const PLOT = {
  id: 'plot-1',
  hillId: 'hill-1',
  name: 'Lô 1',
  areaHa: null,
  treeCount: null,
  plantingYear: null,
  isActive: true,
};
const HILL = { id: 'hill-1', name: 'Đồi 1', areaHa: '2.500', plots: [PLOT] };

test.beforeEach(async ({ page }) => {
  await mockSession(page);
  await page.route('**/api/farm/plots', (route) =>
    route.request().method() === 'GET'
      ? route.fulfill({ json: [HILL] })
      : route.fulfill({ status: 201, json: PLOT }),
  );
});

test('xem đồi và lô, thêm lô mới', async ({ page }) => {
  await page.goto('/farm/plots/get-list');
  await expect(page.getByText('2,5 ha')).toBeVisible();
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);

  await page.getByRole('link', { name: 'Thêm lô' }).click();
  await page.getByLabel('Thuộc đồi').selectOption('hill-1');
  await page.getByLabel('Tên lô').fill('Lô 2');
  await page.getByLabel('Diện tích (ha)').fill('0,75');
  await page.getByLabel('Năm trồng').fill('2024');
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);

  const saving = page.waitForRequest((request) => request.method() === 'POST');
  await page.getByRole('button', { name: 'Lưu' }).click();
  expect((await saving).postDataJSON()).toEqual({
    hillId: 'hill-1',
    name: 'Lô 2',
    areaHa: '0.75',
    treeCount: null,
    plantingYear: 2024,
    isActive: true,
  });
  await expect(page).toHaveURL('/farm/plots/get-list');
});

test('đổi tên đồi, để trống diện tích', async ({ page }) => {
  await page.route('**/api/farm/plots/hills/hill-1', (route) => route.fulfill({ json: HILL }));
  await page.goto('/farm/plots/get-list');
  await page.getByRole('link', { name: 'Đồi 1' }).click();
  await expect(page.getByLabel('Diện tích (ha)')).toHaveValue('2,5');

  await page.getByLabel('Tên đồi').fill('Đồi Bắc');
  await page.getByLabel('Diện tích (ha)').fill('');
  const saving = page.waitForRequest((request) => request.method() === 'PUT');
  await page.getByRole('button', { name: 'Lưu' }).click();

  expect((await saving).postDataJSON()).toEqual({ name: 'Đồi Bắc', areaHa: null });
});

test('xóa lô đã có dữ liệu thì báo cách ẩn', async ({ page }) => {
  const message = 'Lô đã có dữ liệu nên không xóa được. Bỏ tick "Đang dùng" để ẩn lô';
  await page.route('**/api/farm/plots/plot-1', (route) =>
    route.fulfill({ status: 409, json: { code: 'CONFLICT', message } }),
  );
  await page.goto('/farm/plots/process/plot-1');

  await page.getByRole('button', { name: 'Xóa lô' }).click();
  await page.getByRole('button', { name: 'Xóa', exact: true }).click();

  await expect(page.getByRole('alert')).toContainText(message);
  await expect(page.getByLabel('Đang dùng')).toBeChecked();
});
