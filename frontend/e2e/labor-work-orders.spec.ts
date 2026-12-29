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
  doneAt: null as string | null,
  paidAt: null as string | null,
  note: '',
  isLate: false,
  deduction: '0.00',
  deductionReason: '',
  paidAmount: null as string | null,
  paidSoFar: '0',
  leftAmount: null as string | null,
};
const WAGES = {
  dueTotal: '2000000.00',
  jobs: { dueAmount: '2000000.00', dueCount: 1, lateCount: 1, unpricedCount: 1, doingCount: 1 },
  salaryDueAmount: null as string | null,
  salaries: null as object | null,
  paidThisMonth: '1300000.00',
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

test.beforeEach(async ({ page }) => {
  await page.clock.setFixedTime('2026-12-17T03:00:00Z');
  await mockSession(page);
  await page.route(`${API}/wages`, (route) => route.fulfill({ json: WAGES }));
});

test('điền tiền cho một người, ghi luôn cho người cùng việc', async ({ page }) => {
  await mockOrders(page, {});
  await page.goto('/labor/work-orders/get-list');
  const card = page.getByRole('listitem').filter({ hasText: 'Tuấn' });

  // Chưa có giá thì chưa trả được
  await card.getByRole('button', { name: 'Việc khác của Tuấn' }).click();
  await card.getByRole('button', { name: 'Đánh dấu đã xong' }).click();
  await expect(card.getByRole('button', { name: 'Trả tiền' })).toHaveCount(0);

  await card.getByRole('link', { name: 'Ghi giá' }).click();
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
  await mockOrders(page, {
    ...PRICED,
    status: 'done',
    isLate: true,
    doneAt: '2026-12-17T02:00:00Z',
  });
  await page.goto('/labor/work-orders/get-list');
  const card = page.getByRole('listitem').filter({ hasText: 'Tuấn' });
  await expect(card).toContainText('14/12 đến 16/12 (3 ngày)');
  await expect(card).toContainText('Trễ 1 ngày');
  await card.getByRole('button', { name: 'Trả tiền' }).click();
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
  await expect(card).toContainText('1.900.000');
  await expect(card).toContainText('Trả ngày 17/12');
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
  await card.getByRole('button', { name: 'Trả tiền' }).click();

  const paying = page.waitForRequest(`${API}/order-1/status`);
  await card.getByRole('button', { name: 'Đúng, đã trả' }).click();
  expect((await paying).postDataJSON()).toEqual({
    status: 'paid',
    paidFrom: 'bank',
    payer: '',
    deduction: null,
  });
  await expect(card).toContainText('Trả ngày 17/12');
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

test('đưa trước cho thợ rồi xóa lần trả ghi nhầm', async ({ page }) => {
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
  await page.getByRole('link', { name: 'Đưa trước' }).click();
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
    /Đã đưa 500\.000.*1\.500\.000/s,
  );
  await page.getByRole('link', { name: 'Đưa trước' }).click();
  await box.getByRole('button', { name: /^Xóa/ }).click();
  await box.getByRole('button', { name: 'Xóa', exact: true }).click();
  await expect(box.locator('app-money-list')).toHaveCount(0);
});

test('Cần trả gồm cả tiền khoán và lương, trả lương phải hỏi lại', async ({ page }) => {
  const salary = {
    staffId: 'staff-1',
    month: '2026-12-01',
    name: 'Người A',
    position: 'Kỹ thuật',
    workedDays: '1.0',
    payMethod: 'monthly',
    payRate: '9000000.00',
    amount: '4645161',
    paidOn: null,
    part: { days: 16, monthDays: 31, startedOn: '2026-12-16', endedOn: null },
  };
  const unrated = [{ staffId: 'staff-2', name: 'Người B', position: 'Quản lý vườn' }];
  await page.route(`${API}/wages`, (route) =>
    route.fulfill({
      json: {
        ...WAGES,
        dueTotal: '6645161.00',
        salaryDueAmount: '4645161',
        salaries: { due: [salary], unrated, paid: [{ ...salary, paidOn: '2026-12-17' }] },
      },
    }),
  );
  await mockOrders(page, { ...PRICED, status: 'done' });
  const paid: object[] = [];
  await page.route('**/api/labor/salaries/staff-1/payment*', (route) => {
    expect(route.request().headers()['x-screen-code']).toBe('labor.salaries');
    if (route.request().method() === 'POST') paid.push(route.request().postDataJSON() as object);
    return route.fulfill({ status: 204 });
  });
  await page.goto('/labor/work-orders/get-list');

  // Thẻ Tiền công nằm trong Chi phí
  const tabs = page.getByRole('navigation', { name: 'Màn hình trong mục này' });
  await expect(tabs.getByRole('link')).toHaveText([/Chi phí/, /Tiền công/, /Vật tư/]);
  const card = page.locator('app-work-orders-due-card');
  await expect(card).toContainText('6.645.161');
  await expect(card).toContainText('1 việc đã xong, 1 việc trễ hạn');
  await expect(card).toContainText('Đã trả 1.300.000');

  const person = page.getByRole('listitem').filter({ hasText: 'Người A' });
  await expect(person).toContainText('Lương tháng 12/2026');
  await expect(person).toContainText('16/31 ngày, vào làm 16/12');
  await person.getByRole('button', { name: 'Trả lương' }).click();
  await expect(person).toContainText('Tháng này chưa hết');
  expect(paid).toEqual([]);
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
  await person.getByRole('button', { name: 'Đúng, đã trả' }).click();
  await expect.poll(() => paid.length).toBe(1);
  expect(paid[0]).toMatchObject({ month: '2026-12-01', amount: '4645161' });

  // Người chưa đặt lương nằm ở Chưa có giá, lương đã trả bấm nhầm thì hủy được
  await page.getByRole('button', { name: 'Chưa có giá (2)' }).click();
  await expect(page.getByRole('listitem').filter({ hasText: 'Người B' })).toContainText(
    'Chưa đặt mức lương',
  );
  await page.getByRole('button', { name: 'Đã trả', exact: true }).click();
  await person.getByRole('button', { name: 'Hủy lần trả' }).click();
  const cancelling = page.waitForRequest((request) => request.method() === 'DELETE');
  await person.getByRole('button', { name: 'Đúng, hủy' }).click();
  expect((await cancelling).url()).toContain('month=2026-12-01');
});
