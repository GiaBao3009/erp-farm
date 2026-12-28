import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

import { horizontalOverflow, mockSession } from './session';

const PLOT = {
  id: 'plot-1',
  treeCount: null,
  plantingYear: null,
  isActive: true,
};
const HILL = { id: 'hill-1', name: 'Đồi 1', areaHa: '2.500', plots: [PLOT] };

test.beforeEach(async ({ page }) => {
  await mockSession(page);
  await page.route('**/api/farm/plots', (route) => route.fulfill({ json: [HILL] }));
  await page.route('**/api/farm/plots/hills', (route) =>
    route.fulfill({ status: 201, json: HILL }),
  );
});

test('xem các đồi, thêm đồi mới', async ({ page }) => {
  await page.goto('/farm/plots/get-list');
  await expect(page.getByText('2,5 ha')).toBeVisible();
  // Hy bỏ phần lô 28/12/2026
  await expect(page.locator('main')).not.toContainText(/lô/i);
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);

  await page.getByRole('link', { name: 'Thêm đồi' }).click();
  await page.getByLabel('Tên đồi').fill('Đồi 6');
  await page.getByLabel('Diện tích (ha)').fill('0,75');
  await page.getByLabel('Năm trồng').fill('2024');
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);

  const saving = page.waitForRequest((request) => request.method() === 'POST');
  await page.getByRole('button', { name: 'Lưu' }).click();
  expect((await saving).postDataJSON()).toEqual({
    name: 'Đồi 6',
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

  expect((await saving).postDataJSON()).toEqual({
    name: 'Đồi Bắc',
    areaHa: null,
    treeCount: null,
    plantingYear: null,
    isActive: true,
  });
});

test('xóa đồi đã có dữ liệu thì báo cách ẩn', async ({ page }) => {
  const message =
    'Đồi đã có dữ liệu nên không xóa được. Bỏ tick "Đang canh tác" để ẩn khi giao việc';
  await page.route('**/api/farm/plots/hills/hill-1', (route) =>
    route.fulfill({ status: 409, json: { code: 'CONFLICT', message } }),
  );
  await page.goto('/farm/plots/process/hill-1');

  await page.getByRole('button', { name: 'Xóa đồi' }).click();
  await page.getByRole('button', { name: 'Xóa', exact: true }).click();

  await expect(page.getByRole('alert')).toContainText(message);
  await expect(page.getByLabel('Đang canh tác')).toBeChecked();
});

test('mỗi đồi hiện hôm nay ai đang làm gì', async ({ page }) => {
  const work = { plotId: 'plot-1', status: 'in_progress', isLate: false };
  await page.route('**/api/farm/plots/today', (route) =>
    route.fulfill({
      json: {
        workers: [
          {
            ...work,
            id: 'w1',
            workerName: 'An',
            taskName: 'Cắt cỏ',
            entries: [{ checkOutAt: null }],
          },
          { ...work, id: 'w2', workerName: 'Bình', taskName: 'Cắt cỏ', entries: [] },
        ],
        staff: [
          { id: 's1', name: 'Người A', plotId: 'plot-1', kind: 'other', note: 'Sửa máy bơm' },
        ],
      },
    }),
  );
  await page.goto('/farm/plots/get-list');

  const today = page.getByRole('region', { name: 'Hôm nay Đồi 1' });
  await expect(today.getByText('Cắt cỏ')).toHaveCount(1);
  await expect(today.getByRole('listitem').filter({ hasText: 'An' })).toContainText('Đang làm');
  await expect(today.getByRole('listitem').filter({ hasText: 'Bình' })).toContainText(
    'Chưa vào làm',
  );
  await expect(today).toContainText('Sửa máy bơm');
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
});
