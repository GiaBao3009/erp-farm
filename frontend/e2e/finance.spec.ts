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
  paidFrom: 'cash',
  payer: '',
};
const LOAN = {
  id: 'entry-1',
  kind: 'loan',
  direction: 'income',
  movedOn: '2026-12-05',
  dayTotal: '6000000.00',
  amount: '6000000.00',
  party: 'Ngân hàng A',
  note: 'Kỳ hạn 1 năm',
  paidFrom: 'bank',
  payer: '',
};
// Khoản vay còn 5 ngày tới hạn
const OPEN_LOAN = {
  id: 'entry-1',
  party: 'Ngân hàng A',
  enteredOn: '2026-12-05',
  amount: '6000000.00',
  note: '',
  dueOn: '2027-01-02',
  annualRate: '8.50',
  repaid: '2000000.00',
  left: '4000000.00',
  daysLeft: 5,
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

// Sổ ghi: hôm nay có một món trả hộ và lương, trước đó là khoản vay
const BOOK = [
  {
    ...LOAN,
    id: 'expense-1',
    kind: 'expense',
    direction: 'spending',
    movedOn: '2026-12-28',
    amount: '400000.00',
    party: '',
    note: 'Ống béc',
    paidFrom: 'member',
    payer: 'Người B',
    dayTotal: '-9000000.00',
  },
  {
    ...LOAN,
    id: null,
    kind: 'salary',
    direction: 'spending',
    movedOn: '2026-12-28',
    amount: '9000000.00',
    party: '',
    note: '',
    dayTotal: '-9000000.00',
  },
  LOAN,
];

async function openCapital(page: Page, path = '/capital/overview/get-list'): Promise<void> {
  await page.route('**/api/capital/ledger?*', (route) =>
    route.fulfill({ json: { items: BOOK, hasMore: false } }),
  );
  await page.route('**/api/capital/ledger/summary', (route) =>
    route.fulfill({
      json: {
        totals: [
          { kind: 'loan', amount: '6000000.00' },
          { kind: 'contribution', amount: '9000000.00' },
          { kind: 'loan_repayment', amount: '2000000.00' },
        ],
        fundLeft: '12000000.00',
        cashLeft: '2000000.00',
        bankLeft: '10000000.00',
        farmCost: '1000000.00',
        loanLeft: '4000000.00',
        depositLeft: '0',
        advanceLeft: '0',
        memberAdvanceLeft: '0',
        memberDebts: [{ name: 'Người B', amount: '700000.00' }],
        members: [{ name: 'Người A', amount: '9000000.00' }],
        lenders: [
          {
            name: 'Ngân hàng A',
            borrowed: '6000000.00',
            repaid: '2000000.00',
            left: '4000000.00',
            interest: '300000.00',
          },
        ],
      },
    }),
  );
  await page.route('**/api/capital/ledger/month?*', (route) =>
    route.fulfill({
      json: { opening: '5000000', income: '8000000', spending: '1000000', closing: '12000000' },
    }),
  );
  await page.route('**/api/capital/ledger/loans', (route) => route.fulfill({ json: [OPEN_LOAN] }));
  await page.goto(path);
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
            advanceAmount: '500000.00',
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
            advanceAmount: '0',
            isUnpaid: false,
          },
        ],
      },
    }),
  );
  await openExpenses(page);
  const month = page.waitForRequest(/labor-costs\?from=2026-12-01&to=2026-12-31/);
  await page.getByRole('link', { name: 'Tiền công' }).click();
  await page.getByRole('link', { name: 'Xem theo từng thợ' }).click();
  await month;

  const row = page.locator('tbody tr');
  await expect(row).toHaveCount(2);
  await expect(page.locator('app-stat-cards')).toContainText('5.000.000');

  await page.getByRole('button', { name: 'Còn nợ (1)' }).click();
  await expect(row).toHaveCount(1);
  await expect(row).toContainText('Thợ A');
  await expect(row).toContainText('2.000.000');
  await expect(row).toContainText('1 việc chưa ghi tiền');
  await expect(row).toContainText('Đã ứng 500.000');

  await page.getByRole('button', { name: 'Đã trả hết (1)' }).click();
  await expect(row).toHaveCount(1);
  await expect(row).toContainText('Thợ B');
  await expectAccessible(page);
});

test('Tài chính: Tổng quan chỉ có số chính, nhắc khoản sắp phải trả', async ({ page }) => {
  await mockSession(page);
  await openCapital(page);

  await expect(page.locator('app-stat-cards')).toContainText('4.000.000');
  // Mục đang bằng 0 thì không có thẻ
  await expect(page.locator('app-stat-cards')).not.toContainText('tạm ứng');
  const fund = page.locator('app-capital-fund-summary');
  await expect(fund).toContainText('12.000.000');
  await expect(page.locator('.places')).toContainText(/Tiền mặt.*2\.000\.000/s);
  await expect(page.locator('.places')).toContainText(/Ngân hàng.*10\.000\.000/s);
  await expect(page.locator('app-capital-members')).toContainText('Người A');
  await expect(page.locator('.flow')).toContainText('Hiện còn');
  await expectAccessible(page);

  // Tổng từng loại bấm mới mở
  await expect(fund.getByText('Chi phí vườn')).toBeHidden();
  await fund.getByText('Tiền vào từ đâu').click();
  await expect(fund).toContainText(/Góp vốn.*9\.000\.000/s);
  await expect(fund.getByText('Chi phí vườn')).toBeVisible();
  await expectAccessible(page);

  await page.getByRole('link', { name: /Sắp phải trả: Ngân hàng A.*Còn 5 ngày/ }).click();
  await expect(page).toHaveURL('/capital/payables/get-list');
});

test('Sổ ghi: xếp theo ngày, lọc, sửa đúng chỗ, xóa có hỏi lại, ghi khoản mới', async ({
  page,
}) => {
  await mockSession(page);
  const month = page.waitForRequest(/ledger\?from=2026-12-01&to=2026-12-31&page=1/);
  await openCapital(page, '/capital/ledger/get-list');
  await month;

  const days = page.locator('.day');
  await expect(days).toHaveCount(2);
  await expect(days.first()).toContainText('Hôm nay');
  await expect(days.first().getByRole('heading')).toContainText('-9.000.000');
  await expect(days.last().getByRole('heading')).toContainText('+6.000.000');
  await expect(days.last()).toContainText('Ngân hàng A · Kỳ hạn 1 năm · Chuyển khoản');
  await expectAccessible(page);

  // Dòng gộp lương không bấm được. Món trả hộ thì mở đúng chỗ đã ghi
  await expect(days.first().locator('summary')).toHaveCount(1);
  await days.first().locator('summary').click();
  await expect(days.first().getByText('Người B trả hộ')).toBeVisible();
  await expect(page.getByRole('link', { name: 'Sửa Chi phí khác' })).toHaveAttribute(
    'href',
    '/finance/expenses/process/expense-1',
  );

  let deleted = 0;
  await page.route('**/api/capital/ledger/entry-1', (route) => {
    deleted += 1;
    return route.fulfill({ status: 204 });
  });
  await days.last().locator('summary').click();
  await page.getByRole('button', { name: 'Xóa Vay tiền' }).click();
  await expectAccessible(page);
  expect(deleted).toBe(0);
  await page.getByRole('button', { name: 'Xóa', exact: true }).click();
  await expect.poll(() => deleted).toBe(1);

  const income = page.waitForRequest(/ledger\?.*direction=income/);
  await page.getByRole('button', { name: 'Tiền vào', exact: true }).click();
  await income;
  const loans = page.waitForRequest(/ledger\?.*kind=loan&/);
  await page.getByLabel('Loại').selectOption('Vay tiền');
  await loans;
  const year = page.waitForRequest(/ledger\?from=2026-01-01&to=2026-12-31/);
  await page.getByRole('button', { name: 'Năm' }).click();
  await year;

  let sent: object | undefined;
  await page.route('**/api/capital/ledger', (route) => {
    sent = route.request().postDataJSON();
    return route.fulfill({ status: 201 });
  });
  await page.getByRole('link', { name: 'Ghi khoản mới' }).click();
  await page.getByLabel('Loại khoản').selectOption('Trả lãi vay');
  await page.getByLabel('Tên người hoặc ngân hàng').fill('Ngân hàng A');
  await page.getByLabel('Số tiền').fill('300000');
  await expectAccessible(page);
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page).toHaveURL('/capital/ledger/get-list');
  expect(sent).toMatchObject({ kind: 'loan_interest', party: 'Ngân hàng A', amount: '300000' });
});

test('Tài chính: xuất Excel đúng tháng đang chọn', async ({ page }) => {
  await mockSession(page);
  await openCapital(page);
  await page.route('**/api/capital/ledger/export?*', (route) =>
    route.fulfill({ body: 'file', contentType: 'application/octet-stream' }),
  );

  await page.getByRole('button', { name: 'Kỳ trước' }).click();
  await expect(page.locator('.flow')).toContainText('Cuối tháng còn');
  const sent = page.waitForRequest(/export\?from=2026-11-01&to=2026-11-30/);
  const download = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Xuất Excel' }).click();
  await sent;
  expect((await download).suggestedFilename()).toBe('Tai-chinh-2026-11.xlsx');
});

test('Vật tư: đã mua, đã dùng theo đồi', async ({ page }) => {
  await mockSession(page);
  const supply = { supplyId: 'supply-1', name: 'Phân A', unit: 'kg' };
  await page.route('**/api/finance/supply-costs?*', (route) =>
    route.fulfill({
      json: {
        boughtAmount: '2000000',
        usedAmount: '1600000',
        bought: [
          {
            ...supply,
            category: 'fertilizer',
            quantity: '15',
            amount: '2000000',
            unpricedCount: 1,
          },
        ],
        hills: [
          {
            hillName: 'Đồi 1',
            amount: '1000000',
            supplies: [{ ...supply, quantity: '8.5', amount: '1000000', hasUnpriced: false }],
          },
          {
            hillName: null,
            amount: '600000',
            supplies: [{ ...supply, quantity: '3', amount: '600000', hasUnpriced: true }],
          },
        ],
      },
    }),
  );
  await openExpenses(page);
  const month = page.waitForRequest(/supply-costs\?from=2026-12-01&to=2026-12-31/);
  await page.getByRole('link', { name: 'Vật tư', exact: true }).click();
  await month;

  await expect(page.locator('app-stat-cards')).toContainText('2.000.000');
  await expect(page.locator('.hills')).toContainText(/Đồi 1.*8,5 kg/s);
  await expect(page.locator('.hills')).toContainText('Dùng chung cả vườn');
  await expect(page.getByText('chưa ghi giá')).toHaveCount(2);
  await expectAccessible(page);
});

test('cổ đông chỉ thấy Tài chính, không có nút ghi và xóa', async ({ page }) => {
  await mockSession(page, { ...ADMIN, permissions: { 'capital.ledger': VIEW } });
  await openCapital(page, '/capital/ledger/get-list');

  await expect(page.locator('.day').last()).toContainText('Ngân hàng A');
  await expect(page.locator('summary')).toHaveCount(0);
  await expect(page.getByRole('link', { name: 'Ghi khoản mới' })).toBeHidden();
  await expect(page.getByRole('button', { name: /Xóa/ })).toHaveCount(0);
  await expect(page.getByRole('link', { name: 'Nhân công' })).toBeHidden();
  await page.goto('/finance/expenses/get-list');
  await expect(page).toHaveURL('/settings/menu/main');
});

test('sửa chi phí khác đã ghi, đổi sang người trả hộ', async ({ page }) => {
  await mockSession(page);
  await openExpenses(page);
  await expect(page.locator('app-money-list')).toContainText('Tiền mặt · Quản trị');
  let sent: object | undefined;
  await page.route('**/api/finance/expenses/expense-1', (route) => {
    if (route.request().method() === 'GET') return route.fulfill({ json: EXPENSE });
    sent = route.request().postDataJSON() as object;
    return route.fulfill({ status: 204 });
  });

  await page.getByRole('link', { name: 'Sửa Ống béc' }).click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Sửa chi phí khác');
  await expect(page.getByLabel('Số tiền')).toHaveValue('150.000');
  // Ghi chú nhỏ, nghiêng, nhắc không ghi trùng
  await expect(page.locator('.tip').first()).toHaveCSS('font-style', 'italic');
  await page.getByLabel('Số tiền').fill('180.000');
  await page.getByLabel('Người trả hộ').check();
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page.getByText('Không được để trống')).toBeVisible();
  await page.getByLabel('Ai trả hộ').fill('Người B');
  await expect(page.getByText('Đừng ghi thêm Ứng tiền túi')).toBeVisible();
  await expectAccessible(page);
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page).toHaveURL('/finance/expenses/get-list');
  expect(sent).toMatchObject({ amount: '180000', paidFrom: 'member', payer: 'Người B' });
});

test('Nợ: khoản vay, hạn vay, người trả hộ, bấm Trả gốc thì điền sẵn', async ({ page }) => {
  await mockSession(page);
  const paid = {
    ...OPEN_LOAN,
    id: 'entry-2',
    party: 'Ngân hàng D',
    left: '0',
    repaid: '0',
    daysLeft: 40,
  };
  await openCapital(page, '/capital/payables/get-list');
  await page.route('**/api/capital/ledger/loans', (route) =>
    route.fulfill({ json: [OPEN_LOAN, paid] }),
  );
  await page.reload();
  await expect(page.locator('.money-rows').first()).toContainText(/Người B.*700\.000/s);
  await page.locator('summary', { hasText: 'Tổng theo từng nơi cho vay' }).press('Enter');
  await expect(page.getByText('Lãi đã trả')).toBeVisible();
  // Trả xong thì gấp lại
  await expect(page.getByText('Ngân hàng D')).toBeHidden();
  // Mở bằng phím vì Playwright bấm hụt khi trang điện thoại vừa đổi chiều cao, chạm thật vẫn mở
  await page.locator('summary', { hasText: 'Đã trả xong (1)' }).press('Enter');
  await expect(page.getByText('Ngân hàng D')).toBeVisible();
  // Mọi lần trả gốc đã gắn khoản vay thì không nhắc
  await expect(page.getByText('chưa ghi trả cho khoản nào')).toHaveCount(0);
  await expectAccessible(page);
  const loans = page.locator('app-payables-loans').first();
  await expect(loans).toContainText('Còn 5 ngày');
  await expect(loans).toContainText('8,5% một năm');

  let sent: object | undefined;
  await page.route('**/api/capital/ledger', (route) => {
    sent = route.request().postDataJSON() as object;
    return route.fulfill({ status: 201 });
  });
  await loans.getByRole('link', { name: 'Trả gốc Ngân hàng A' }).click();
  await expect(page.getByLabel('Loại khoản')).toHaveValue('loan_repayment');
  await expect(page.getByLabel('Trả cho khoản vay nào')).toHaveValue('entry-1');
  await expect(page.getByText('Chỉ ghi tiền gốc')).toBeVisible();
  await page.getByLabel('Số tiền').fill('1.000.000');
  await expectAccessible(page);
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page).toHaveURL('/capital/ledger/get-list');
  expect(sent).toMatchObject({ loanId: 'entry-1', party: 'Ngân hàng A', amount: '1000000' });
});

test('Tài chính: vay mới có ngày đáo hạn, rút tiền không hỏi tên', async ({ page }) => {
  await mockSession(page);
  const sent: object[] = [];
  await page.route('**/api/capital/ledger', (route) => {
    sent.push(route.request().postDataJSON() as object);
    return route.fulfill({ status: 201 });
  });

  await page.goto('/capital/ledger/process');
  await page.getByLabel('Loại khoản').selectOption('Vay tiền');
  await page.getByLabel('Tên người hoặc ngân hàng').fill('Ngân hàng C');
  await page.getByLabel('Số tiền').fill('5.000.000');
  await page.getByLabel('Ngày đáo hạn').fill('2027-12-28');
  await page.getByLabel('Lãi suất').fill('8,5');
  await expect(page.getByText('Tiền vào đâu')).toBeVisible();
  await expect(page.getByLabel('Người trả hộ')).toHaveCount(0);
  await expectAccessible(page);
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page).toHaveURL('/capital/ledger/get-list');

  await page.goto('/capital/ledger/process');
  await page.getByLabel('Loại khoản').selectOption('Rút ngân hàng ra tiền mặt');
  await expect(page.getByLabel('Tên người hoặc ngân hàng')).toHaveCount(0);
  await expect(page.getByText('Tiền từ đâu')).toHaveCount(0);
  await page.getByLabel('Số tiền').fill('200.000');
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page).toHaveURL('/capital/ledger/get-list');

  expect(sent[0]).toMatchObject({ dueOn: '2027-12-28', annualRate: '8.5', loanId: null });
  expect(sent[1]).toMatchObject({ kind: 'cash_withdrawal', party: '', dueOn: null });
});

test('Còn phải trả: xem, ghi khoản mới, trả một phần', async ({ page }) => {
  await mockSession(page);
  const land = {
    id: 'pay-1',
    kind: 'land',
    party: 'Người C',
    amount: '9000000.00',
    paid: '4000000.00',
    left: '5000000.00',
    incurredOn: '2026-11-01',
    dueOn: '2026-12-25',
    daysLeft: -3,
    note: '',
  };
  const supply = { ...land, id: 'pay-2', kind: 'supply', party: 'Đại lý D', paid: '0' };
  let created: object | undefined;
  await page.route('**/api/capital/payables', (route) => {
    if (route.request().method() === 'GET') {
      return route.fulfill({
        json: { left: '14000000.00', items: [land, { ...supply, left: '9000000.00' }] },
      });
    }
    created = route.request().postDataJSON() as object;
    return route.fulfill({ status: 201 });
  });
  let paid: object | undefined;
  await page.route('**/api/capital/payables/pay-1/payments', (route) => {
    paid = route.request().postDataJSON() as object;
    return route.fulfill({ status: 201 });
  });

  await page.goto('/capital/overview/get-list');
  await page.getByRole('link', { name: 'Nợ', exact: true }).click();
  await expect(page.getByText('14.000.000')).toBeVisible();
  await expect(page.locator('.payable').first()).toContainText('Quá hạn 3 ngày');
  await expectAccessible(page);

  // Trả một phần, không quá số còn nợ
  await page.getByRole('link', { name: 'Trả Người C' }).click();
  await expect(page.getByLabel('Số tiền trả lần này')).toHaveValue('5.000.000');
  await expect(page.getByText('Đừng ghi lại lần nữa')).toBeVisible();
  await page.getByLabel('Số tiền trả lần này').fill('6.000.000');
  await page.getByRole('button', { name: 'Ghi lần trả' }).click();
  await expect(page.getByText('Nhiều hơn số còn nợ')).toBeVisible();
  await page.getByLabel('Số tiền trả lần này').fill('2.000.000');
  await expectAccessible(page);
  await page.getByRole('button', { name: 'Ghi lần trả' }).click();
  await expect(page).toHaveURL('/capital/payables/get-list');
  expect(paid).toMatchObject({ amount: '2000000', paidFrom: 'bank', paidOn: '2026-12-28' });

  // Vật tư mua chịu: tiền lấy từ phiếu nhập kho, không sửa ở đây
  await page.getByRole('link', { name: 'Sửa Đại lý D' }).click();
  await expect(page.getByLabel('Phải trả cho ai')).toHaveValue('Đại lý D');
  await expect(page.getByLabel('Số tiền còn nợ')).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Xóa khoản này' })).toHaveCount(0);

  await page.goto('/capital/payables/process');
  await page.getByLabel('Nợ tiền gì').selectOption('Tiền đất');
  await page.getByLabel('Phải trả cho ai').fill('Người E');
  await page.getByLabel('Số tiền còn nợ').fill('3.000.000');
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page).toHaveURL('/capital/payables/get-list');
  expect(created).toMatchObject({ kind: 'land', amount: '3000000', dueOn: null });
});

test('Nạp Excel: xem trước, dòng nghi trùng không chọn sẵn, chỉ lưu dòng được chọn', async ({
  page,
}) => {
  await mockSession(page);
  const row = {
    row: 5,
    status: 'new',
    message: '',
    enteredOn: '2026-12-01',
    kind: 'Góp vốn',
    party: 'Người A',
    note: 'Lần 1',
    amount: '9000000',
    paidFrom: 'bank',
    payer: '',
    dueOn: null,
  };
  let sentFile = '';
  await page.route('**/api/capital/ledger/import/preview', (route) => {
    sentFile = (route.request().postDataJSON() as { file: string }).file;
    return route.fulfill({
      json: {
        savedCount: 538,
        rows: [
          row,
          { ...row, row: 6, kind: 'Chi phí vườn', party: '', note: 'Cơm', amount: '50000' },
          { ...row, row: 7, status: 'similar', kind: 'Chi phí vườn', party: '', note: 'Ống béc' },
          { ...row, row: 8, status: 'error', message: 'Ngày này chưa tới', enteredOn: null },
        ],
      },
    });
  });
  let saved: object | undefined;
  await page.route('**/api/capital/ledger/import', (route) => {
    saved = route.request().postDataJSON() as object;
    return route.fulfill({ status: 201 });
  });

  await page.goto('/capital/ledger/get-list');
  await page.getByRole('link', { name: 'Nạp Excel' }).click();
  await expect(page.getByRole('button', { name: /^Lưu/ })).toHaveCount(0);
  await page
    .getByLabel('Chọn file Excel')
    .setInputFiles({ name: 'so.xlsx', mimeType: 'application/zip', buffer: Buffer.from('abc') });

  await expect(page.getByText('Bỏ qua 538 dòng đã nạp trước đây.')).toBeVisible();
  expect(sentFile).toBe(Buffer.from('abc').toString('base64'));
  await expect(page.getByText('Ngày này chưa tới')).toBeVisible();
  // Dòng lỗi không có ô chọn, dòng nghi trùng chưa chọn
  await expect(page.getByRole('checkbox')).toHaveCount(3);
  await expect(page.getByRole('checkbox', { name: /Ống béc/ })).not.toBeChecked();
  await expect(page.getByRole('checkbox', { name: /Lần 1/ })).toBeChecked();
  await expectAccessible(page);

  await page.getByRole('checkbox', { name: /Cơm/ }).uncheck();
  await page.getByRole('button', { name: 'Lưu 1 dòng' }).click();
  await expect(page).toHaveURL('/capital/ledger/get-list');
  expect(saved).toMatchObject({ rows: [5] });
});

test('Nợ: chỉ có quyền Còn phải trả thì không thấy và không tải khoản vay', async ({ page }) => {
  await mockSession(page, { ...ADMIN, permissions: { 'capital.payables': VIEW } });
  let asked = 0;
  page.on('request', (request) => {
    if (request.url().includes('/api/capital/ledger')) asked += 1;
  });
  await page.goto('/capital/payables/get-list');
  await expect(page.getByText('Không còn nợ ai')).toBeVisible();
  expect(asked).toBe(0);
});
