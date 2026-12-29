import AxeBuilder from '@axe-core/playwright';
import { expect, Page, test } from '@playwright/test';

import { ADMIN, horizontalOverflow, mockSession } from './session';

const PERSON = {
  id: 'staff-1',
  name: 'Người A',
  position: 'Kỹ thuật',
  isActive: true,
  startedOn: null as string | null,
  endedOn: null as string | null,
  workedDays: '1.5',
  offDays: 1,
  isLocked: false,
  days: [
    { date: '2026-12-01', status: 'full', works: [] as object[] },
    { date: '2026-12-02', status: 'half', works: [] as object[] },
    { date: '2026-12-03', status: 'off', works: [] as object[] },
  ],
};
const DAILY = {
  staffId: 'staff-1',
  name: 'Người A',
  position: 'Kỹ thuật',
  workedDays: '1.5',
  payMethod: 'daily',
  payRate: '300000.00',
  amount: '450000',
  paidOn: null as string | null,
  part: null,
};

test.beforeEach(({ page }) => page.clock.setFixedTime('2026-12-28T03:00:00Z'));

async function expectAccessible(page: Page): Promise<void> {
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
}

test('Người làm tháng: chấm hôm nay ngay trên dòng, chấm bù trong lịch', async ({ page }) => {
  await mockSession(page);
  await page.route('**/api/labor/staff?*', (route) =>
    route.fulfill({ json: [{ ...PERSON, startedOn: '2026-12-02' }] }),
  );
  const sent: object[] = [];
  await page.route('**/api/labor/staff/staff-1/days', (route) => {
    expect(route.request().headers()['x-screen-code']).toBe('labor.staff');
    sent.push(route.request().postDataJSON() as object);
    return route.fulfill({ status: 204 });
  });
  // Trang Chấm công có cả người làm tháng lẫn thợ khoán
  await page.goto('/labor/attendance/get-list');

  const list = page.locator('app-staff-days');
  await expect(list).toContainText('Kỹ thuật, vào làm từ 02/12, 1,5 ngày công');
  await list.getByRole('button', { name: 'Cả ngày', exact: true }).click();
  await expect.poll(() => sent.length).toBe(1);

  // Mở lịch: ngày trước khi vào làm và ngày chưa tới thì không chấm được
  await list.getByRole('button', { name: /^Người A/ }).click();
  const calendar = page.locator('app-staff-days-calendar');
  await expect(calendar.getByRole('button', { name: 'Ngày 2: Nửa ngày' })).toBeVisible();
  await expect(calendar.getByRole('button', { name: 'Ngày 1: Cả ngày' })).toBeDisabled();
  await expect(calendar.getByRole('button', { name: 'Ngày 29: Chưa chấm' })).toBeDisabled();
  await expectAccessible(page);
  await calendar.getByRole('button', { name: 'Ngày 3: Nghỉ' }).click();
  await calendar.getByRole('button', { name: 'Nghỉ', exact: true }).click();
  await expect.poll(() => sent.length).toBe(2);
  expect(sent).toEqual([
    { date: '2026-12-28', status: 'full' },
    { date: '2026-12-03', status: null },
  ]);

  const previous = page.waitForRequest(/labor\/staff\?month=2026-11-01/);
  await calendar.getByRole('button', { name: 'Kỳ trước' }).click();
  await previous;
});

test('Người làm tháng: nghỉ hẳn phải hỏi lại, bấm tên để cho làm lại', async ({ page }) => {
  await mockSession(page);
  let person = PERSON;
  await page.route('**/api/labor/staff?*', (route) => route.fulfill({ json: [person] }));
  const sent: object[] = [];
  await page.route('**/api/labor/staff/staff-1/left', (route) => {
    const body = route.request().postDataJSON() as { isLeft: boolean };
    sent.push(body);
    person = { ...PERSON, isActive: !body.isLeft };
    return route.fulfill({ status: 204 });
  });
  await page.goto('/labor/attendance/get-list');

  await page.getByRole('button', { name: 'Việc khác của Người A' }).click();
  await expect(page.getByRole('link', { name: 'Mức lương' })).toBeVisible();
  await page.getByRole('button', { name: 'Nghỉ hẳn' }).click();
  await expect(page.getByText('Lương chưa trả vẫn nằm ở Tiền công')).toBeVisible();
  expect(sent).toEqual([]);
  await expectAccessible(page);
  await page.getByRole('button', { name: 'Đúng, nghỉ hẳn' }).click();

  await page.getByRole('button', { name: 'Người A, làm lại' }).click();
  await expect(page.getByRole('button', { name: 'Cả ngày', exact: true })).toBeVisible();
  expect(sent).toEqual([{ isLeft: true }, { isLeft: false }]);
});

test('một nút Thêm người: chọn Người làm tháng, ghi ngày vào làm và mức lương', async ({
  page,
}) => {
  await mockSession(page);
  const options = { workers: [], plots: [], tasks: [], supplies: [], lastSprays: [] };
  await page.route('**/api/labor/attendance/options', (route) => route.fulfill({ json: options }));
  let sent: object | undefined;
  await page.route('**/api/labor/staff', (route) => {
    sent = route.request().postDataJSON() as object;
    return route.fulfill({ status: 201 });
  });
  await page.goto('/labor/attendance/get-list');
  await page.getByRole('link', { name: 'Thêm người' }).click();
  await page.getByRole('link', { name: 'Người làm tháng' }).click();
  await expect(page).toHaveURL('/labor/staff/process');

  await page.getByLabel('Tên', { exact: true }).fill('Người B');
  await page.getByLabel('Công việc').fill('Kỹ thuật');
  await expect(page.getByLabel('Vào làm từ ngày')).toHaveValue('2026-12-28');
  await page.getByLabel('Vào làm từ ngày').fill('2026-12-16');
  await page.getByLabel('Tiền một tháng').fill('9.000.000');
  await expectAccessible(page);
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page).toHaveURL('/labor/attendance/get-list');
  expect(sent).toEqual({
    name: 'Người B',
    position: 'Kỹ thuật',
    startedOn: '2026-12-16',
    rate: { payMethod: 'monthly', payRate: '9000000' },
  });
});

test('Người làm tháng: ghi trong ngày ở đồi nào, làm gì', async ({ page }) => {
  await mockSession(page);
  const today = { date: '2026-12-28', status: 'full', works: [] as object[] };
  await page.route('**/api/labor/staff?*', (route) =>
    route.fulfill({ json: [{ ...PERSON, days: [...PERSON.days, today] }] }),
  );
  await page.route('**/api/labor/staff/plots', (route) =>
    route.fulfill({ json: [{ id: 'plot-1', name: 'Lô 1', hillName: 'Đồi 1' }] }),
  );
  let sent: object | undefined;
  await page.route('**/api/labor/staff/staff-1/works', (route) => {
    sent = route.request().postDataJSON() as object;
    const { plotId, kind, note } = sent as { plotId: string | null; kind: string; note: string };
    const hillName = plotId && 'Đồi 1';
    today.works = [...today.works, { id: `w${today.works.length + 1}`, hillName, kind, note }];
    return route.fulfill({ status: 201 });
  });
  await page.route('**/api/labor/staff/staff-1/works/w1', (route) => {
    today.works = today.works.slice(1);
    return route.fulfill({ status: 204 });
  });
  await page.goto('/labor/staff/get-list');
  await page.getByRole('button', { name: /^Người A/ }).click();

  const works = page.getByRole('region', { name: 'Ở đồi nào, làm gì Người A' });
  await works.getByRole('combobox', { name: /^Đồi/ }).selectOption('plot-1');
  await works.getByRole('combobox', { name: /^Việc/ }).selectOption('other');
  await works.getByLabel('Ghi chú').fill('Sửa máy bơm');
  await works.getByRole('button', { name: 'Thêm đồi' }).click();
  await expect(works.getByText('Đồi 1: Việc khác')).toBeVisible();
  expect(sent).toEqual({
    date: '2026-12-28',
    plotId: 'plot-1',
    kind: 'other',
    note: 'Sửa máy bơm',
  });
  await expect(works.getByLabel('Ghi chú')).toHaveValue('');
  await expectAccessible(page);

  // Tưới tất cả các đồi trong một dòng
  await works.getByRole('combobox', { name: /^Đồi/ }).selectOption('Tất cả các đồi');
  await works.getByRole('combobox', { name: /^Việc/ }).selectOption('watering');
  await works.getByRole('button', { name: 'Thêm đồi' }).click();
  await expect(works.getByText('Tất cả các đồi: Tưới')).toBeVisible();
  expect(sent).toEqual({ date: '2026-12-28', plotId: null, kind: 'watering', note: '' });

  await works.getByRole('button', { name: 'Bỏ Đồi 1' }).click();
  await expect(works.getByRole('listitem')).toHaveText([/Tất cả các đồi: Tưới/]);

  // Ngày nghỉ thì không hỏi ở đồi nào
  await page.getByRole('button', { name: 'Ngày 3: Nghỉ' }).click();
  await expect(works).toHaveCount(0);
});

test('Người làm tháng: tháng đã trả lương thì khóa', async ({ page }) => {
  await mockSession(page);
  await page.route('**/api/labor/staff?*', (route) =>
    route.fulfill({ json: [{ ...PERSON, isLocked: true }] }),
  );
  await page.goto('/labor/staff/get-list');
  await page.getByRole('button', { name: /^Người A/ }).click();

  await expect(page.getByText('Tháng này đã trả lương')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Cả ngày', exact: true })).toHaveCount(0);
});

test('Lương: xem cách tính, trả lương phải hỏi lại', async ({ page }) => {
  await mockSession(page);
  await page.route('**/api/labor/salaries?*', (route) =>
    route.fulfill({
      json: { total: '450000', paid: '0', unpaid: '450000', items: [DAILY] },
    }),
  );
  let sent: object | undefined;
  await page.route('**/api/labor/salaries/staff-1/payment', (route) => {
    sent = route.request().postDataJSON() as object;
    return route.fulfill({ status: 201 });
  });
  await page.goto('/labor/salaries/get-list');

  const card = page.locator('app-salaries-salary-card');
  await expect(card).toContainText('450.000');
  await expect(card).toContainText('1,5 ngày công');
  await card.getByRole('button', { name: 'Trả lương' }).click();
  await expect(card).toContainText('Tháng này chưa hết');
  expect(sent).toBeUndefined();
  await expectAccessible(page);

  await card.getByRole('button', { name: 'Đúng, đã trả' }).click();
  await expect
    .poll(() => sent)
    .toEqual({
      month: '2026-12-01',
      paidOn: '2026-12-28',
      amount: '450000',
      paidFrom: 'bank',
      payer: '',
    });
});

test('Lương: đặt mức lương, hủy lần trả bấm nhầm', async ({ page }) => {
  await mockSession(page);
  await page.route('**/api/labor/salaries?*', (route) =>
    route.fulfill({
      json: {
        total: '450000',
        paid: '450000',
        unpaid: '0',
        items: [{ ...DAILY, paidOn: '2026-12-28' }],
      },
    }),
  );
  let rate: object | undefined;
  await page.route('**/api/labor/salaries/staff-1/rate', (route) => {
    rate = route.request().postDataJSON() as object;
    return route.fulfill({ status: 204 });
  });
  await page.goto('/labor/salaries/get-list');

  const card = page.locator('app-salaries-salary-card');
  await card.getByRole('button', { name: 'Hủy lần trả' }).click();
  const cancelled = page.waitForRequest(
    (request) => request.method() === 'DELETE' && /payment\?month=2026-12/.test(request.url()),
  );
  await page.route('**/api/labor/salaries/staff-1/payment?*', (route) =>
    route.fulfill({ status: 204 }),
  );
  await card.getByRole('button', { name: 'Đúng, hủy' }).click();
  await cancelled;

  await card.getByRole('link', { name: 'Đặt mức lương' }).click();
  await page.getByLabel('Cách trả').selectOption('Lương tháng');
  await page.getByLabel('Tiền một tháng').fill('9.000.000');
  await expectAccessible(page);
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect.poll(() => rate).toEqual({ payMethod: 'monthly', payRate: '9000000' });
});

test('quản lý vườn chấm công được nhưng không thấy lương', async ({ page }) => {
  const permissions = { 'labor.staff': ADMIN.permissions['labor.staff'] };
  await mockSession(page, { ...ADMIN, permissions });
  await page.goto('/labor/staff/get-list');

  await expect(page.getByRole('heading', { level: 1, name: 'Người làm tháng' })).toBeVisible();
  await expect(page.getByRole('link', { name: 'Lương', exact: true })).toHaveCount(0);
  await page.getByRole('link', { name: 'Thêm người' }).click();
  await expect(page.getByLabel('Tên', { exact: true })).toBeVisible();
  await expect(page.getByLabel('Tiền một tháng')).toHaveCount(0);
  await page.goto('/labor/salaries/get-list');
  await expect(page).not.toHaveURL(/salaries/);
});
