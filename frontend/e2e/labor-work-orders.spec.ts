import AxeBuilder from '@axe-core/playwright';
import { expect, Page, test } from '@playwright/test';

import { ADMIN, horizontalOverflow, mockSession } from './session';

const API = '**/api/labor/work-orders';

const ORDER = {
  id: 'order-1',
  workerId: 'worker-1',
  workerName: 'Tuấn',
  taskName: 'Cắt cỏ',
  plotId: 'plot-1',
  plotName: 'Lô 1',
  hillName: 'Đồi 1',
  startDate: '2026-12-14',
  endDate: '2026-12-16',
  pricingMethod: null as string | null,
  quantity: null,
  unit: null,
  unitPrice: null,
  amount: null as string | null,
  status: 'in_progress',
  doneAt: null,
  paidAt: null as string | null,
  note: '',
  isLate: false,
  deduction: '0.00',
  deductionReason: '',
  paidAmount: null as string | null,
  paidSoFar: '0',
  leftAmount: null as string | null,
};
const PRICED = {
  ...ORDER,
  pricingMethod: 'lump_sum',
  amount: '2000000.00',
  leftAmount: '2000000.00',
};

// BE giả giữ trạng thái của một việc, đủ để thử cả luồng xong việc rồi trả tiền
async function mockOrders(page: Page, order: Partial<typeof ORDER>) {
  let current = { ...ORDER, ...order };
  await page.route(`${API}?*`, (route) =>
    route.fulfill({ json: { items: [current], hasMore: false } }),
  );
  await page.route(`${API}/order-1`, (route) =>
    route.fulfill({ json: { ...current, sameUnpricedWorkers: ['An', 'Bình'], payments: [] } }),
  );
  await page.route(`${API}/order-1/pricing`, (route) => route.fulfill({ status: 204 }));
  await page.route(`${API}/order-1/finish-question`, (route) =>
    route.fulfill({ json: { kind: 'mowing', supplies: null, planned: [], lastSprays: [] } }),
  );
  await page.route(`${API}/order-1/status`, (route) => {
    const input = route.request().postDataJSON() as { status: string; deductionReason?: string };
    const isPaid = input.status === 'paid';
    current = {
      ...current,
      status: input.status,
      paidAt: isPaid ? '2026-12-17T03:00:00Z' : null,
      deduction: input.deductionReason ? '100000.00' : '0.00',
      deductionReason: input.deductionReason ?? '',
      paidAmount: input.deductionReason ? '1900000.00' : '2000000.00',
    };
    return route.fulfill({ json: current });
  });
}

test.beforeEach(({ page }) => mockSession(page));

test('điền tiền cho một người, ghi luôn cho người cùng việc', async ({ page }) => {
  await mockOrders(page, {});
  await page.goto('/labor/work-orders/get-list');
  const card = page.getByRole('listitem').filter({ hasText: 'Tuấn' });
  await expect(card).toContainText('Chưa có tiền');

  // Chưa có tiền thì chưa trả được
  await card.getByRole('button', { name: 'Đánh dấu đã xong' }).click();
  await expect(card).toContainText('Chưa thanh toán');
  await expect(card.getByRole('button', { name: 'Trả hết' })).toHaveCount(0);

  await card.getByRole('link', { name: 'Nhập tiền' }).click();
  await expect(page.getByRole('heading', { name: 'Tiền khoán của Tuấn' })).toBeVisible();
  await page.getByLabel('Số tiền khoán').fill('2tr');
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page.getByRole('alert')).toContainText('Chỉ nhập số');
  await page.getByLabel('Số tiền khoán').fill('2.000.000');
  await page.getByRole('checkbox', { name: 'An, Bình' }).check();
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);

  const saving = page.waitForRequest(`${API}/order-1/pricing`);
  await page.getByRole('button', { name: 'Lưu' }).click();
  const request = await saving;
  expect(request.headers()['x-screen-code']).toBe('labor.work-orders');
  expect(request.postDataJSON()).toEqual({
    pricingMethod: 'lump_sum',
    quantity: null,
    unit: null,
    unitPrice: null,
    amount: '2000000',
    applyToSame: true,
  });
  await expect(page).toHaveURL('/labor/work-orders/get-list');
});

test('khoán theo diện tích, số dễ hiểu nhầm thì bắt nhập lại', async ({ page }) => {
  await mockOrders(page, {});
  await page.goto('/labor/work-orders/process/order-1');
  await page.getByText('Theo diện tích').click();
  await page.getByLabel('Diện tích (ha)').fill('1.500');
  await page.getByLabel('Đơn giá').fill('1234567');
  await expect(page.getByRole('alert')).toContainText('dấu phẩy');
  await page.getByLabel('Diện tích (ha)').fill('0,35');

  const saving = page.waitForRequest(`${API}/order-1/pricing`);
  await page.getByRole('button', { name: 'Lưu' }).click();
  expect((await saving).postDataJSON()).toMatchObject({
    pricingMethod: 'area',
    quantity: '0.35',
    unitPrice: '1234567',
    amount: null,
  });
});

test('việc trễ hạn: trừ tiền kèm lý do rồi khóa', async ({ page }) => {
  await mockOrders(page, { ...PRICED, status: 'done', isLate: true });
  await page.goto('/labor/work-orders/get-list');
  const card = page.getByRole('listitem').filter({ hasText: 'Tuấn' });
  await expect(card).toContainText('Trễ hạn');
  await card.getByRole('button', { name: 'Trả hết' }).click();
  await expect(card).toContainText('App không tự trừ');

  // Trừ quá tiền khoán hoặc thiếu lý do thì chưa trả
  await card.getByLabel('Trừ bớt').fill('2.000.001');
  await card.getByRole('button', { name: 'Đúng, đã trả' }).click();
  await expect(card).toContainText('Không được lớn hơn số còn phải trả');
  await expect(card).toContainText('Không được để trống');
  await card.getByLabel('Trừ bớt').fill('100.000');
  await card.getByLabel('Lý do trừ').fill('Trễ hạn');
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);

  const paying = page.waitForRequest(`${API}/order-1/status`);
  await card.getByRole('button', { name: 'Đúng, đã trả' }).click();
  expect((await paying).postDataJSON()).toEqual({
    status: 'paid',
    paidFrom: 'bank',
    payer: '',
    deduction: '100000',
    deductionReason: 'Trễ hạn',
  });
  await expect(card).toContainText('Đã thanh toán');
  await expect(card).toContainText('Thực trả 1.900.000');
  await expect(card.getByRole('button')).toHaveCount(0);
  await expect(card.getByRole('link')).toHaveCount(0);

  // Gõ thẳng đường dẫn sửa cũng không có form
  await page.goto('/labor/work-orders/process/order-1');
  await expect(page.getByText('đã thanh toán nên không sửa được')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Lưu' })).toHaveCount(0);
});

test('đủ công thì trả nguyên, không cần nhập gì', async ({ page }) => {
  await mockOrders(page, { ...PRICED, status: 'done' });
  await page.goto('/labor/work-orders/get-list');
  const card = page.getByRole('listitem').filter({ hasText: 'Tuấn' });
  await card.getByRole('button', { name: 'Trả hết' }).click();

  const paying = page.waitForRequest(`${API}/order-1/status`);
  await card.getByRole('button', { name: 'Đúng, đã trả' }).click();
  expect((await paying).postDataJSON()).toEqual({
    status: 'paid',
    paidFrom: 'bank',
    payer: '',
    deduction: null,
  });
  await expect(card).toContainText('Thực trả 2.000.000');
});

test('chỉ có quyền Xem thì không có nút ghi tiền hay đổi trạng thái', async ({ page }) => {
  const viewOnly = { view: true, create: false, update: false, delete: false };
  await mockSession(page, { ...ADMIN, permissions: { 'labor.work-orders': viewOnly } });
  await mockOrders(page, PRICED);
  await page.goto('/labor/work-orders/get-list');

  await expect(page.getByText('Tuấn')).toBeVisible();
  await expect(page.getByRole('listitem').getByRole('button')).toHaveCount(0);
  await expect(page.getByRole('listitem').getByRole('link')).toHaveCount(0);
});

test('ứng trước cho thợ rồi xóa lần trả ghi nhầm', async ({ page }) => {
  let payments: object[] = [];
  const order = () => ({
    ...PRICED,
    paidSoFar: payments.length ? '500000.00' : '0',
    leftAmount: payments.length ? '1500000.00' : '2000000.00',
  });
  await page.route(`${API}?*`, (route) =>
    route.fulfill({ json: { items: [order()], hasMore: false } }),
  );
  await page.route(`${API}/order-1`, (route) =>
    route.fulfill({ json: { ...order(), sameUnpricedWorkers: [], payments } }),
  );
  let sent: Record<string, string> = {};
  await page.route(`${API}/order-1/payments`, (route) => {
    sent = route.request().postDataJSON() as Record<string, string>;
    payments = [{ id: 'pay-1', ...sent }];
    return route.fulfill({ status: 201 });
  });
  await page.route(`${API}/order-1/payments/pay-1`, (route) => {
    payments = [];
    return route.fulfill({ status: 204 });
  });

  await page.goto('/labor/work-orders/get-list');
  await page.getByRole('link', { name: 'Ứng, trả bớt' }).click();
  await expect(page.getByText('Đừng ghi thêm ở Chi phí khác')).toBeVisible();
  const box = page.locator('app-work-orders-payments');
  await box.getByLabel('Số tiền trả lần này').fill('3.000.000');
  await box.getByRole('button', { name: 'Ghi lần trả' }).click();
  await expect(box).toContainText('Nhiều hơn số còn phải trả');

  await box.getByLabel('Số tiền trả lần này').fill('500.000');
  await box.getByLabel('Tiền mặt').check();
  await box.getByRole('button', { name: 'Ghi lần trả' }).click();
  await expect(box.locator('app-money-list')).toContainText('500.000');
  await expect(box).toContainText('1.500.000');
  expect(sent).toMatchObject({ amount: '500000', paidFrom: 'cash', payer: '' });
  // Lưu xong thì ô nhập trống lại, không báo lỗi
  await expect(box.getByLabel('Số tiền trả lần này')).toHaveValue('');
  await expect(box.locator('.error')).toHaveCount(0);
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);

  await page.goto('/labor/work-orders/get-list');
  await expect(page.getByRole('listitem').filter({ hasText: 'Tuấn' })).toContainText(
    /Đã trả 500\.000.*còn.*1\.500\.000/s,
  );
  await page.getByRole('link', { name: 'Ứng, trả bớt' }).click();
  await box.getByRole('button', { name: /^Xóa/ }).click();
  await box.getByRole('button', { name: 'Xóa', exact: true }).click();
  await expect(box.locator('app-money-list')).toHaveCount(0);
});
