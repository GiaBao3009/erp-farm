import AxeBuilder from '@axe-core/playwright';
import { expect, Page, test } from '@playwright/test';

import { ADMIN, horizontalOverflow, mockSession } from './session';

const VIEW = { view: true, create: false, update: false, delete: false };
const SUMMARY = {
  total: '2200003',
  labor: { amount: '1800000', count: 1 },
  salaries: { amount: '9000000', count: 1 },
  supplies: { amount: '250003', count: 2, unpricedCount: 1 },
  otherAmount: '150000',
  otherCount: 1,
  previousTotal: '1790000',
  changePercent: '23',
};
const EXPENSE = {
  id: 'expense-1',
  spentOn: '2026-12-01',
  amount: '150000.00',
  note: 'Ống béc',
  createdByName: 'Quản trị',
};
const LOAN = {
  id: 'entry-1',
  kind: 'loan',
  enteredOn: '2026-12-05',
  amount: '6000000.00',
  party: 'Ngân hàng A',
  note: 'Kỳ hạn 1 năm',
};

test.beforeEach(({ page }) => page.clock.setFixedTime('2026-12-28T03:00:00Z'));

async function openExpenses(page: Page): Promise<void> {
  await page.route('**/api/finance/expenses?*', (route) =>
    route.fulfill({ json: { items: [EXPENSE], hasMore: false } }),
  );
  await page.route('**/api/finance/expenses/summary?*', (route) =>
    route.fulfill({ json: SUMMARY }),
  );
  await page.goto('/finance/expenses/get-list');
}

async function openCapital(page: Page): Promise<void> {
  await page.route('**/api/finance/capital?*', (route) =>
    route.fulfill({ json: { items: [LOAN], hasMore: false } }),
  );
  await page.route('**/api/finance/capital/summary', (route) =>
    route.fulfill({
      json: {
        totals: [{ kind: 'loan', amount: '6000000.00' }],
        loanLeft: '4000000.00',
        depositLeft: '0',
        advanceLeft: '0',
      },
    }),
  );
  await page.goto('/finance/capital/get-list');
}

async function expectAccessible(page: Page): Promise<void> {
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
}

test('Chi phí: tổng theo tháng, đổi sang ngày và năm', async ({ page }) => {
  await mockSession(page);
  const month = page.waitForRequest(/summary\?from=2026-12-01&to=2026-12-31/);
  await openExpenses(page);
  await month;

  await expect(page.locator('app-expenses-cost-summary')).toContainText('2.200.003');
  await expect(page.locator('app-expenses-cost-summary')).toContainText('1.800.000');
  await expect(page.locator('app-expenses-cost-summary')).toContainText('9.000.000');
  await expect(page.locator('app-expenses-cost-summary')).toContainText('Tăng 23%');
  await expect(page.locator('app-expenses-cost-summary')).toContainText('Kỳ trước: 1.790.000');
  await expect(page.getByText('1 phiếu nhập kho chưa ghi giá mua')).toBeVisible();
  await expect(page.locator('app-money-list')).toContainText('Ống béc');
  await expectAccessible(page);

  await expect(page.getByRole('button', { name: 'Kỳ sau' })).toBeDisabled();
  const previous = page.waitForRequest(/summary\?from=2026-11-01&to=2026-11-30/);
  await page.getByRole('button', { name: 'Kỳ trước' }).click();
  await previous;
  await expect(page.getByText('Tháng 11/2026')).toBeVisible();

  const year = page.waitForRequest(/summary\?from=2026-01-01&to=2026-12-31/);
  await page.getByRole('button', { name: 'Năm', exact: true }).click();
  await year;
  const today = page.waitForRequest(/summary\?from=2026-12-28&to=2026-12-28/);
  await page.getByRole('button', { name: 'Ngày', exact: true }).click();
  await today;
  const picked = page.waitForRequest(/summary\?from=2026-12-01&to=2026-12-01/);
  await page.getByLabel('Chọn ngày').fill('2026-12-01');
  await page.getByLabel('Chọn ngày').blur();
  await picked;
});

test('Chi phí: người không được xem lương thì không có thẻ Lương', async ({ page }) => {
  await mockSession(page);
  await openExpenses(page);
  await page.route('**/api/finance/expenses/summary?*', (route) =>
    route.fulfill({ json: { ...SUMMARY, salaries: null } }),
  );
  await page.reload();

  await expect(page.locator('app-expenses-cost-summary')).toContainText('Không gồm lương');
  await expect(page.locator('app-expenses-cost-summary')).not.toContainText('lần trả lương');
});

test('ghi chi phí khác, gửi lại sau khi mất sóng vẫn dùng một mã', async ({ page }) => {
  await mockSession(page);
  await openExpenses(page);
  const sent: Record<string, string>[] = [];
  await page.route('**/api/finance/expenses', (route) => {
    sent.push(route.request().postDataJSON());
    return sent.length === 1 ? route.abort() : route.fulfill({ status: 201 });
  });

  await page.getByRole('link', { name: 'Ghi chi phí khác' }).click();
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page.getByText('Không được để trống').first()).toBeVisible();
  await page.getByLabel('Mua cái gì').fill('20 ống béc');
  await page.getByLabel('Số tiền').fill('150.000');
  await expectAccessible(page);
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page.getByRole('alert')).toContainText('Không kết nối được máy chủ');
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page).toHaveURL('/finance/expenses/get-list');

  expect(sent[1]['requestId']).toBe(sent[0]['requestId']);
  expect(sent[1]).toMatchObject({ amount: '150000', note: '20 ống béc', spentOn: '2026-12-28' });
});

test('xóa khoản ghi sai phải hỏi lại', async ({ page }) => {
  await mockSession(page);
  await openExpenses(page);
  let deleted = 0;
  await page.route('**/api/finance/expenses/expense-1', (route) => {
    deleted += 1;
    return route.fulfill({ status: 204 });
  });

  await page.getByRole('button', { name: 'Xóa Ống béc' }).click();
  await expect(page.getByText('Xóa hẳn khoản này?')).toBeVisible();
  expect(deleted).toBe(0);
  await page.getByRole('button', { name: 'Xóa', exact: true }).click();
  await expect.poll(() => deleted).toBe(1);
});

test('Nhân công: tổng đã trả, còn nợ, lọc từng thợ', async ({ page }) => {
  await mockSession(page);
  await page.route('**/api/finance/labor-costs?*', (route) =>
    route.fulfill({
      json: {
        doneCount: 4,
        doneAmount: '7000000.00',
        paidAmount: '5000000.00',
        unpaidAmount: '2000000.00',
        unpricedCount: 1,
        workers: [
          {
            workerId: 'worker-1',
            workerName: 'Thợ A',
            doneCount: 3,
            doneAmount: '6000000.00',
            paidAmount: '4000000.00',
            unpaidAmount: '2000000.00',
            unpricedCount: 1,
            isUnpaid: true,
          },
          {
            workerId: 'worker-2',
            workerName: 'Thợ B',
            doneCount: 1,
            doneAmount: '1000000.00',
            paidAmount: '1000000.00',
            unpaidAmount: '0.00',
            unpricedCount: 0,
            isUnpaid: false,
          },
        ],
      },
    }),
  );
  await openExpenses(page);
  const month = page.waitForRequest(/labor-costs\?from=2026-12-01&to=2026-12-31/);
  await page.getByRole('link', { name: 'Nhân công' }).click();
  await month;

  const row = page.locator('tbody tr');
  await expect(row).toHaveCount(2);
  await expect(page.locator('app-stat-cards')).toContainText('5.000.000');

  await page.getByRole('button', { name: 'Còn nợ (1)' }).click();
  await expect(row).toHaveCount(1);
  await expect(row).toContainText('Thợ A');
  await expect(row).toContainText('2.000.000');
  await expect(row).toContainText('1 việc chưa ghi tiền');

  await page.getByRole('button', { name: 'Đã trả hết (1)' }).click();
  await expect(row).toHaveCount(1);
  await expect(row).toContainText('Thợ B');
  await expectAccessible(page);
});

test('Tài chính: nợ còn lại, tổng từng loại, lọc, ghi khoản mới', async ({ page }) => {
  await mockSession(page);
  await openCapital(page);

  await expect(page.locator('app-stat-cards')).toContainText('4.000.000');
  await expect(page.locator('.totals')).toContainText('Rút tiết kiệm');
  await expect(page.locator('app-money-list')).toContainText('Vay tiền: Ngân hàng A');
  await expectAccessible(page);
  const filtered = page.waitForRequest(/capital\?.*kind=loan$/);
  await page.getByLabel('Loại').selectOption('Vay tiền');
  await filtered;

  let sent: object | undefined;
  await page.route('**/api/finance/capital', (route) => {
    sent = route.request().postDataJSON();
    return route.fulfill({ status: 201 });
  });
  await page.getByRole('link', { name: 'Ghi khoản mới' }).click();
  await page.getByLabel('Loại khoản').selectOption('Trả lãi vay');
  await page.getByLabel('Tên người hoặc ngân hàng').fill('Ngân hàng A');
  await page.getByLabel('Số tiền').fill('300000');
  await expectAccessible(page);
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page).toHaveURL('/finance/capital/get-list');
  expect(sent).toMatchObject({ kind: 'loan_interest', party: 'Ngân hàng A', amount: '300000' });
});

test('cổ đông chỉ thấy Tài chính, không có nút ghi và xóa', async ({ page }) => {
  await mockSession(page, { ...ADMIN, permissions: { 'finance.capital': VIEW } });
  await openCapital(page);

  await expect(page.locator('app-money-list')).toContainText('Ngân hàng A');
  await expect(page.getByRole('link', { name: 'Ghi khoản mới' })).toBeHidden();
  await expect(page.getByRole('button', { name: /Xóa/ })).toHaveCount(0);
  await expect(page.getByRole('link', { name: 'Nhân công' })).toBeHidden();
  await page.goto('/finance/expenses/get-list');
  await expect(page).toHaveURL('/settings/menu/main');
});
