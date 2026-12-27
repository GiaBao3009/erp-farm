import AxeBuilder from '@axe-core/playwright';
import { expect, Page, test } from '@playwright/test';

import { ADMIN, EMPTY_DASHBOARD, horizontalOverflow, mockSession } from './session';

const SPRAYING = {
  id: 'log-1',
  kind: 'spraying',
  plotName: 'Lô 1',
  hillName: 'Đồi 1',
  doneOn: '2026-12-28',
  quarantineUntil: '2027-01-04',
  isQuarantined: true,
  note: 'Xịt ngừa nấm',
  supplies: [{ name: 'Thuốc A', unit: 'chai', quantity: '2.500' }],
  createdByName: 'Quản trị',
  isCancelled: false,
};
const OPTIONS = {
  plots: [{ id: 'plot-1', name: 'Lô 1', hillName: 'Đồi 1' }],
  supplies: [
    {
      id: 'a',
      name: 'Thuốc A',
      category: 'pesticide',
      unit: 'chai',
      quantity: '10.000',
      quarantineDays: 7,
    },
    {
      id: 'b',
      name: 'Thuốc B',
      category: 'pesticide',
      unit: 'gói',
      quantity: '3.000',
      quarantineDays: 14,
    },
    {
      id: 'd',
      name: 'Máy bơm',
      category: 'tool',
      unit: 'cái',
      quantity: '1',
      quarantineDays: null,
    },
    {
      id: 'c',
      name: 'Đã hết',
      category: 'fertilizer',
      unit: 'kg',
      quantity: '0.000',
      quarantineDays: null,
    },
  ],
};

async function mockLogs(page: Page, items: object[] = [SPRAYING]): Promise<void> {
  await page.route('**/api/farm/farm-logs?*', (route) =>
    route.fulfill({ json: { items, hasMore: false } }),
  );
  await page.route('**/api/farm/farm-logs/options', (route) => route.fulfill({ json: OPTIONS }));
}

async function expectAccessible(page: Page): Promise<void> {
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
}

test('Xem chi tiết, lọc và hủy nhật ký', async ({ page }) => {
  await mockSession(page);
  await mockLogs(page);
  let cancelled = 0;
  await page.route('**/api/farm/farm-logs/log-1/cancellation', (route) => {
    cancelled += 1;
    return route.fulfill({ status: 204 });
  });
  await page.goto('/farm/farm-logs/get-list');

  await expect(page.getByText('Cách ly, hết ngày 04/01/2027')).toBeVisible();
  await expect(page.getByText('Thuốc A: 2,5 chai')).toBeHidden();
  await page.getByText('Xịt ngừa nấm').click();
  await expect(page.getByText('Thuốc A: 2,5 chai')).toBeVisible();
  await expectAccessible(page);

  const filtered = page.waitForRequest((request) => request.url().includes('plotId=plot-1'));
  await page.getByRole('combobox', { name: /^Đồi/ }).selectOption('Đồi 1, Lô 1');
  await filtered;

  await page.getByText('Xịt ngừa nấm').click();
  await page.getByRole('button', { name: 'Hủy', exact: true }).click();
  expect(cancelled).toBe(0);
  await page.getByRole('button', { name: 'Hủy nhật ký' }).click();
  await expect.poll(() => cancelled).toBe(1);
});

test('Ghi phun thuốc: tự điền ngày cách ly lớn nhất, gửi vật tư để trừ kho', async ({ page }) => {
  await mockSession(page);
  await mockLogs(page);
  let body: Record<string, unknown> = {};
  await page.route('**/api/farm/farm-logs', (route) => {
    body = route.request().postDataJSON();
    return route.fulfill({ status: 201 });
  });
  await page.goto('/farm/farm-logs/process');

  await page.getByRole('combobox', { name: /^Đồi/ }).selectOption('Đồi 1, Lô 1');
  await expect(page.getByLabel('Số ngày cách ly')).toHaveCount(0);
  await page.getByLabel('Loại việc').selectOption('Phun thuốc');
  await page.getByLabel('Ghi chú').fill('Ngừa nấm');
  await page.getByRole('button', { name: 'Chọn vật tư' }).click();
  await expect(page.getByLabel('Tên vật tư').locator('option')).toHaveCount(3);
  await page.getByLabel('Tên vật tư').selectOption('a');
  await expect(page.getByLabel('Số ngày cách ly')).toHaveValue('7');
  await page.getByLabel('Số lượng').fill('2,5');
  await page.getByRole('button', { name: 'Thêm loại khác' }).click();
  await expect(page.getByLabel('Tên vật tư')).toHaveCount(2);
  await page.getByLabel('Tên vật tư').last().selectOption('b');
  await expect(page.getByLabel('Số ngày cách ly')).toHaveValue('14');
  await page.getByLabel('Số lượng').last().fill('1');
  await expectAccessible(page);

  // Tự sửa rồi thì đổi vật tư không đè lên
  await page.getByLabel('Số ngày cách ly').fill('10');
  await page.getByRole('button', { name: 'Bỏ' }).last().click();
  await expect(page.getByLabel('Số ngày cách ly')).toHaveValue('10');
  await page.getByRole('button', { name: 'Lưu' }).click();

  await expect(page).toHaveURL('/farm/farm-logs/get-list');
  expect(body).toMatchObject({
    kind: 'spraying',
    plotId: 'plot-1',
    quarantineDays: 10,
    note: 'Ngừa nấm',
    supplies: [{ supplyId: 'a', quantity: '2.5' }],
  });
});

test('Tưới thì không gửi ngày cách ly, thiếu hàng thì báo lỗi máy chủ', async ({ page }) => {
  await mockSession(page);
  await mockLogs(page);
  let body: Record<string, unknown> = {};
  await page.route('**/api/farm/farm-logs', (route) => {
    body = route.request().postDataJSON();
    return route.fulfill({
      status: 422,
      json: { code: 'validation_error', message: 'Thuốc A: trong kho chỉ còn 1 chai' },
    });
  });
  await page.goto('/farm/farm-logs/process');
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page.locator('app-field-error', { hasText: /./ })).toHaveCount(2);
  expect(body).toEqual({});

  await page.getByRole('combobox', { name: /^Đồi/ }).selectOption('Đồi 1, Lô 1');
  await page.getByLabel('Loại việc').selectOption('Tưới');
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page.getByRole('alert')).toContainText('trong kho chỉ còn 1 chai');
  expect(body).toMatchObject({ kind: 'watering', quarantineDays: null, supplies: [] });
});

test('Không có quyền tạo, xóa thì không thấy nút', async ({ page }) => {
  const view = { view: true, create: false, update: false, delete: false };
  await mockSession(page, {
    ...ADMIN,
    permissions: { ...ADMIN.permissions, 'farm.farm-logs': view },
  });
  await mockLogs(page);
  await page.goto('/farm/farm-logs/get-list');
  await page.getByText('Xịt ngừa nấm').click();
  await expect(page.getByText('Thuốc A: 2,5 chai')).toBeVisible();
  await expect(page.getByRole('link', { name: 'Ghi nhật ký' })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Hủy', exact: true })).toHaveCount(0);
});

test('Tổng quan hiện đồi đang cách ly và nhật ký gần đây', async ({ page }) => {
  await mockSession(page);
  await page.route('**/api/overview/dashboard', (route) =>
    route.fulfill({
      json: {
        ...EMPTY_DASHBOARD,
        farming: {
          recentLogs: [SPRAYING],
          quarantines: [
            { plotId: 'plot-1', plotName: 'Lô 1', hillName: 'Đồi 1', until: '2027-01-04' },
          ],
        },
      },
    }),
  );
  await page.goto('/overview/dashboard/main');
  const card = page.locator('app-dashboard-farming');
  await expect(card).toContainText('Đang cách ly thuốc, hết ngày 04/01');
  await expect(card).toContainText('Thuốc A 2,5 chai');
  await expectAccessible(page);
});
