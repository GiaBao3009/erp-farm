import AxeBuilder from '@axe-core/playwright';
import { expect, Page, test } from '@playwright/test';

import { ADMIN, EMPTY_DASHBOARD, horizontalOverflow, mockSession } from './session';

const NPK = {
  id: 'npk',
  name: 'Phân NPK 16-16-8',
  category: 'fertilizer',
  unit: 'kg',
  minQuantity: '100.000',
  isActive: true,
  quantity: '70.500',
  isLow: true,
  quarantineDays: null,
  value: '1080000',
  hasUnpriced: false,
};
const SPRAYER = {
  ...NPK,
  id: 'sprayer',
  name: 'Bình phun đeo vai',
  category: 'tool',
  unit: 'cái',
  minQuantity: null,
  quantity: '2.000',
  isLow: false,
  value: null,
  hasUnpriced: true,
};
const STOCK = {
  receiptsToday: 1,
  issuesToday: 2,
  value: { total: '1080000', unpricedCount: 1 },
  supplies: [SPRAYER, NPK],
};
const ISSUE = {
  id: 'issue-1',
  kind: 'issue',
  supplyName: NPK.name,
  unit: 'kg',
  quantity: '29.500',
  unitPrice: null,
  movedOn: '2026-12-28',
  plotName: 'Lô 1',
  hillName: 'Đồi 1',
  note: '',
  createdByName: 'Quản trị',
  isReversed: false,
  isFromFarmLog: false,
};

async function mockStock(page: Page, stock: object = STOCK): Promise<void> {
  await page.route('**/api/warehouse/stock', (route) => route.fulfill({ json: stock }));
  await page.route('**/api/warehouse/stock/plots', (route) =>
    route.fulfill({ json: [{ id: 'plot-1', name: 'Lô 1', hillName: 'Đồi 1' }] }),
  );
}

async function expectAccessible(page: Page): Promise<void> {
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
}

test.beforeEach(async ({ page }) => {
  await mockSession(page);
  await mockStock(page);
});

test('xem số còn lại, tiền hàng và lọc vật tư sắp hết', async ({ page }) => {
  await page.goto('/warehouse/stock/get-list');

  await expect(page.getByText('70,5', { exact: false })).toBeVisible();
  await expect(page.getByText('1.080.000', { exact: false }).first()).toBeVisible();
  await expect(page.getByText('Chưa ghi giá', { exact: true })).toBeVisible();
  await expectAccessible(page);

  await page.getByRole('button', { name: 'Sắp hết' }).click();
  await expect(page.getByText(NPK.name)).toBeVisible();
  await expect(page.getByText(SPRAYER.name)).toHaveCount(0);
  await page.getByRole('button', { name: 'Thuốc' }).click();
  await expect(page.getByText('Không có vật tư nào trong mục này.')).toBeVisible();
});

test('kho trống thì hướng dẫn thêm vật tư', async ({ page }) => {
  await mockStock(page, { ...STOCK, supplies: [] });
  await page.goto('/warehouse/stock/get-list');

  await expect(page.getByText('Kho chưa có vật tư nào')).toBeVisible();
});

test('thêm vật tư', async ({ page }) => {
  await page.route('**/api/warehouse/stock/supplies', (route) =>
    route.fulfill({ status: 201, json: {} }),
  );
  await page.goto('/warehouse/stock/get-list');
  await page.getByRole('link', { name: 'Thêm vật tư' }).click();
  await expect(page.getByRole('heading', { name: 'Thêm vật tư' })).toBeVisible();
  await expectAccessible(page);

  await page.getByLabel('Tên vật tư').fill('Dầu diesel');
  await page.getByLabel('Nhóm').selectOption('other');
  await page.getByLabel('Đơn vị').fill('lít');
  const saving = page.waitForRequest((request) => request.method() === 'POST');
  await page.getByRole('button', { name: 'Lưu' }).click();

  expect((await saving).postDataJSON()).toEqual({
    name: 'Dầu diesel',
    category: 'other',
    unit: 'lít',
    quarantineDays: null,
    minQuantity: null,
    isActive: true,
  });
  await expect(page).toHaveURL('/warehouse/stock/get-list');
});

test('nhập kho có giá, gửi lại sau khi mất sóng vẫn dùng một mã', async ({ page }) => {
  const sent: { requestId: string }[] = [];
  await page.route('**/api/warehouse/stock/receipts', (route) => {
    sent.push(route.request().postDataJSON());
    return sent.length === 1 ? route.abort() : route.fulfill({ status: 201 });
  });
  await page.goto('/warehouse/stock/get-list');
  await page.getByRole('link', { name: 'Nhập kho' }).click();
  await expect(page.getByRole('heading', { name: 'Nhập kho' })).toBeVisible();
  await page.getByLabel('Vật tư').selectOption('npk');
  await page.getByLabel('Số lượng (kg)').fill('50');
  await page.getByLabel('Giá mua 1 kg (đồng)').fill('16.000');
  await expectAccessible(page);

  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page.getByRole('alert')).toBeVisible();
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page).toHaveURL('/warehouse/stock/get-list');

  expect(sent[1]).toMatchObject({ supplyId: 'npk', quantity: '50', unitPrice: '16000' });
  expect(sent[1].requestId).toBe(sent[0].requestId);
});

test('xuất dùng cho một đồi, thiếu hàng thì báo', async ({ page }) => {
  await page.route('**/api/warehouse/stock/issues', (route) =>
    route.fulfill({
      status: 422,
      json: { code: 'VALIDATION', message: 'Trong kho chỉ còn 70,5 kg' },
    }),
  );
  await page.goto('/warehouse/stock/get-list');
  await page.getByRole('link', { name: 'Xuất dùng' }).click();
  await expect(page.getByRole('heading', { name: 'Xuất dùng' })).toBeVisible();
  await page.getByLabel('Vật tư').selectOption('npk');
  await page.getByLabel('Số lượng').fill('80');
  await expectAccessible(page);

  // Chưa chọn đồi thì chưa gửi
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page.getByText('Không được để trống')).toBeVisible();

  await page.getByLabel('Dùng cho đồi nào').selectOption('plot-1');
  const saving = page.waitForRequest((request) => request.method() === 'POST');
  await page.getByRole('button', { name: 'Lưu' }).click();
  expect((await saving).postDataJSON()).toMatchObject({ plotId: 'plot-1', quantity: '80' });
  await expect(page.getByText('Trong kho chỉ còn 70,5 kg')).toBeVisible();
});

test('hủy phiếu ghi sai phải hỏi lại', async ({ page }) => {
  await page.route('**/api/warehouse/stock/movements?*', (route) =>
    route.fulfill({ json: { items: [ISSUE], hasMore: false } }),
  );
  await page.route('**/api/warehouse/stock/movements/issue-1/reversal', (route) =>
    route.fulfill({ status: 204 }),
  );
  await page.goto('/warehouse/stock/get-list');
  await page.getByRole('link', { name: 'Sổ kho' }).click();
  await expect(page.getByText('−29,5 kg')).toBeVisible();
  await expect(page.getByText('Đồi 1, Lô 1', { exact: false })).toBeVisible();
  await page.getByRole('button', { name: 'Hủy phiếu' }).click();
  await expect(page.getByText('Hủy phiếu này?', { exact: false })).toBeVisible();
  await expectAccessible(page);

  const reversing = page.waitForRequest('**/movements/issue-1/reversal');
  await page.getByRole('button', { name: 'Hủy phiếu' }).click();
  await reversing;
});

test('không có quyền xem tiền thì không thấy tiền', async ({ page }) => {
  const permissions = { ...ADMIN.permissions, 'warehouse.prices': undefined };
  await mockSession(page, { ...ADMIN, permissions });
  await mockStock(page, {
    ...STOCK,
    value: null,
    supplies: [{ ...NPK, value: null }],
  });
  await page.goto('/warehouse/stock/get-list');
  await expect(page.getByText(NPK.name)).toBeVisible();
  await expect(page.getByText('Tiền hàng', { exact: false })).toHaveCount(0);

  await page.getByRole('link', { name: 'Nhập kho' }).click();
  await expect(page.getByLabel('Số lượng')).toBeVisible();
  await expect(page.getByLabel('Giá mua', { exact: false })).toHaveCount(0);
});

test('Tổng quan hiện vật tư sắp hết', async ({ page }) => {
  await page.route('**/api/overview/dashboard', (route) =>
    route.fulfill({ json: { ...EMPTY_DASHBOARD, lowSupplies: [NPK] } }),
  );
  await page.goto('/overview/dashboard/main');

  await expect(page.getByRole('heading', { name: 'Vật tư sắp hết' })).toBeVisible();
  await expect(page.getByText('Còn 70,5 kg, mức tối thiểu 100 kg')).toBeVisible();
  await expectAccessible(page);
});
