import AxeBuilder from '@axe-core/playwright';
import { expect, Page, test } from '@playwright/test';

import { ADMIN, horizontalOverflow, mockSession } from './session';

const API = '**/api/labor/attendance';
// 6 giờ 40 sáng ngày 15/12/2026 giờ Việt Nam
const NOW = new Date('2026-12-14T23:40:00Z');

const ITEM = {
  id: 'work-1',
  workerName: 'Tuấn',
  taskName: 'Cắt cỏ',
  taskKind: 'mowing',
  plotId: 'plot-1',
  plotName: 'Lô 1',
  hillName: 'Đồi 1',
  startDate: '2026-12-14',
  endDate: '2026-12-16',
  status: 'in_progress',
  isLate: false,
  note: '',
  photoId: null as string | null,
  supplies: [] as object[],
  startedOn: null as string | null,
};
const LATE = {
  ...ITEM,
  id: 'work-2',
  workerName: 'An',
  taskName: 'Bón phân',
  taskKind: 'fertilizing',
  startDate: '2026-12-10',
  endDate: '2026-12-12',
  isLate: true,
};

const OPTIONS = {
  workers: [
    { id: 'worker-1', name: 'Tuấn', currentTask: 'Cắt cỏ' },
    { id: 'worker-2', name: 'An', currentTask: null },
  ],
  plots: [
    { id: 'plot-1', name: 'Lô 1', hillName: 'Đồi 1', isActive: true },
    { id: 'plot-2', name: 'Lô cũ', hillName: 'Đồi 2', isActive: false },
  ],
  tasks: [{ name: 'Cắt cỏ', kind: 'mowing' }],
  supplies: [
    {
      id: 'supply-1',
      name: 'Thuốc A',
      category: 'pesticide',
      unit: 'chai',
      quantity: '0.000',
      quarantineDays: 7,
      moaGroups: ['IRAC 4A'],
      photoAt: null,
    },
  ],
  lastSprays: [{ plotId: 'plot-1', doneOn: '2026-12-01', moaGroups: ['IRAC 4A'] }],
};
const PLANNED = {
  supplyId: 'supply-1',
  name: 'Thuốc A',
  unit: 'chai',
  quantity: '2.500',
  moaGroups: ['IRAC 4A'],
  photoAt: null,
};

// BE giả giữ ngày vào làm để thử cả luồng trong ngày
async function mockDay(page: Page) {
  const items = [ITEM, LATE].map((item) => ({ ...item }));
  await page.route(API, (route) =>
    route.request().method() === 'GET' ? route.fulfill({ json: items }) : route.fallback(),
  );
  await page.route(`${API}/options`, (route) => route.fulfill({ json: OPTIONS }));
  await page.route(`${API}/entries`, (route) => {
    const { id, workOrderId } = route.request().postDataJSON() as Record<string, string>;
    const item = items.find((own) => own.id === workOrderId);
    if (item) item.startedOn = '2026-12-15';
    return route.fulfill({ status: 201, json: { id, workOrderId, workDate: '2026-12-15' } });
  });
  await page.route(`${API}/*/start`, (route) => {
    const item = items.find(({ id }) => route.request().url().includes(id));
    if (item) item.startedOn = null;
    return route.fulfill({ status: 204 });
  });
  return items;
}

test.beforeEach(async ({ page }) => {
  await mockSession(page);
  await page.clock.install({ time: NOW });
});

test('thêm nhiều người cùng một việc, mỗi người một dòng', async ({ page }) => {
  await mockDay(page);
  await page.route(API, (route) =>
    route.request().method() === 'POST' ? route.fulfill({ status: 201 }) : route.fallback(),
  );
  await page.goto('/labor/attendance/get-list');
  await page.getByRole('link', { name: 'Thêm người' }).click();

  // Chưa chọn ai thì báo lỗi. Đồi chưa canh tác không chọn được
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page.getByText('Chọn ít nhất một người')).toBeVisible();
  await expect(page.getByRole('combobox').locator('option')).toHaveText([
    'Chọn đồi',
    'Tất cả các đồi',
    'Đồi 1',
  ]);

  // Gõ không dấu vẫn tìm được người cũ, Enter thêm người mới, tên gõ dở được thêm khi Lưu
  await page.getByLabel('Tên thợ').fill('tuan');
  await page.getByRole('button', { name: 'Tuấn' }).click();
  await page.getByLabel('Tên thợ').fill('Cường');
  await page.getByLabel('Tên thợ').press('Enter');
  await expect(page.getByText('Đã chọn (2)')).toBeVisible();
  await page.getByLabel('Tên thợ').fill('Dũng');

  // Mỗi người một ô tiền khoán, số dễ hiểu nhầm thì bắt nhập lại, chưa chốt giá thì để trống
  const row = page.getByRole('listitem').filter({ hasText: 'Tuấn' });
  const amount = row.getByRole('textbox');
  await amount.fill('500k');
  await amount.blur();
  await expect(row.getByRole('alert')).toBeVisible();
  await amount.fill('500.000');
  await expect(row.getByRole('alert')).toHaveCount(0);

  await page.getByRole('button', { name: 'Cắt cỏ', exact: true }).click();
  // Bấm việc gần đây thì có sẵn cả loại việc
  await expect(page.getByRole('radio', { name: 'Cắt cỏ' })).toBeChecked();
  await page.getByRole('combobox').selectOption('Tất cả các đồi');
  await expect(page.getByLabel('Từ ngày')).toHaveValue('2026-12-15');
  await page.getByLabel('Đến ngày').fill('2026-12-17');
  await expect(page.getByText('Khoán 3 ngày, quá ngày 17/12 chưa xong là quá hạn.')).toBeVisible();
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);

  // Nút Lưu nằm bên phải nút Quay lại
  const save = await page.getByRole('button', { name: 'Lưu' }).boundingBox();
  const back = await page.getByRole('link', { name: 'Quay lại' }).boundingBox();
  expect(save?.x).toBeGreaterThan(back?.x ?? Infinity);

  const saving = page.waitForRequest((request) => request.method() === 'POST');
  await page.getByRole('button', { name: 'Lưu' }).click();
  const request = await saving;
  expect(request.headers()['x-screen-code']).toBe('labor.attendance');
  const requestId = expect.stringMatching(/^[0-9a-f-]{36}$/) as string;
  expect(request.postDataJSON()).toEqual({
    workers: [
      { requestId, workerId: 'worker-1', workerName: 'Tuấn', amount: '500000' },
      { requestId, workerId: null, workerName: 'Cường', amount: null },
      { requestId, workerId: null, workerName: 'Dũng', amount: null },
    ],
    taskName: 'Cắt cỏ',
    taskKind: 'mowing',
    plotId: null,
    startDate: '2026-12-15',
    endDate: '2026-12-17',
    note: '',
    supplies: [],
  });
  await expect(page).toHaveURL('/labor/attendance/get-list');
});

test('Giao lại việc cũ: đủ người, đồi, vật tư, ngày là hôm nay', async ({ page }) => {
  const old = {
    ...ITEM,
    taskName: 'Phun rầy',
    taskKind: 'spraying',
    status: 'paid',
    note: 'Phun sáng sớm',
    supplies: [PLANNED],
  };
  await page.route(`${API}/options`, (route) => route.fulfill({ json: OPTIONS }));
  // Thợ Bình đã ẩn nên không có trong danh sách chọn, giao lại thì bỏ qua
  await page.route(`${API}/work-1`, (route) =>
    route.fulfill({
      json: {
        ...old,
        coworkers: [
          { id: 'worker-2', name: 'An' },
          { id: 'worker-9', name: 'Bình' },
          { id: 'worker-1', name: 'Tuấn' },
        ],
      },
    }),
  );
  await page.route(API, (route) =>
    route.request().method() === 'POST'
      ? route.fulfill({ status: 201 })
      : route.fulfill({ json: [old] }),
  );
  await page.goto('/labor/attendance/get-list');
  await expect(page.getByText('2,5 chai')).toBeVisible();
  await page.getByRole('button', { name: 'Việc khác của Tuấn' }).click();
  await page.getByRole('link', { name: 'Giao lại' }).click();

  await expect(page.getByRole('heading', { name: 'Giao lại việc' })).toBeVisible();
  await expect(page.getByText('Đã chọn (2)')).toBeVisible();
  await expect(page.getByLabel('Từ ngày')).toHaveValue('2026-12-15');
  await expect(page.getByLabel('Số lượng')).toHaveValue('2,5');
  await expect(page.getByText('Trùng nhóm IRAC 4A')).toBeVisible();
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
  await page.getByLabel('Kèm ảnh').setInputFiles({
    name: 'cho-lam.png',
    mimeType: 'image/png',
    buffer: Buffer.from(
      'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==',
      'base64',
    ),
  });
  await expect(page.getByRole('img', { name: 'Ảnh kèm theo việc' })).toBeVisible();

  const saving = page.waitForRequest((request) => request.method() === 'POST');
  await page.getByRole('button', { name: 'Lưu' }).click();
  expect((await saving).postDataJSON()).toMatchObject({
    workers: [{ workerId: 'worker-2' }, { workerId: 'worker-1' }],
    taskName: 'Phun rầy',
    taskKind: 'spraying',
    plotId: 'plot-1',
    startDate: '2026-12-15',
    endDate: '2026-12-15',
    note: 'Phun sáng sớm',
    supplies: [{ supplyId: 'supply-1', quantity: '2.5' }],
    photo: { replace: { photo: expect.stringMatching(/^\/9j\//) as string } },
  });
});

test('vào làm, bấm nhầm thì quay lại, người quá hạn đứng đầu, thấy tiền từng việc', async ({
  page,
}) => {
  await mockDay(page);
  await page.route('**/api/labor/work-orders/open-amounts', (route) =>
    route.fulfill({
      json: [
        { id: 'work-1', amount: '500000.00' },
        { id: 'work-2', amount: null },
      ],
    }),
  );
  const amounts = page.waitForRequest('**/api/labor/work-orders/open-amounts');
  await page.goto('/labor/attendance/get-list');
  expect((await amounts).headers()['x-screen-code']).toBe('labor.work-orders');

  await expect(page.getByText('Hôm nay, Thứ Ba, 15 tháng 12')).toBeVisible();
  await expect(page.getByText('1 quá hạn, 1 chưa vào làm')).toBeVisible();
  const jobs = page.locator('app-attendance-job-row');
  const [an, tuan] = [jobs.nth(0), jobs.nth(1)];
  await expect(an).toContainText(/An\s+Quá hạn 3 ngày/);
  await expect(an).toContainText('10/12 đến 12/12 (3 ngày). Chưa vào làm');
  await expect(an).toContainText('Chưa có giá');
  await expect(tuan).toContainText('Cắt cỏ, Đồi 1');
  await expect(tuan).toContainText('Hẹn vào làm 14/12, trễ 1 ngày');
  await expect(tuan).toContainText('500.000');

  // Giờ gửi đi là giờ lúc bấm. Vào làm rồi thì nút tiếp theo là Xong việc, không có nút Về
  const sending = page.waitForRequest(`${API}/entries`);
  await tuan.getByRole('button', { name: 'Vào làm' }).click();
  const sent = (await sending).postDataJSON() as { checkInAt: string };
  expect(sent.checkInAt).toMatch(/^2026-12-14T23:4\d:/);
  await expect(tuan).toContainText('Hôm nay là ngày 2/3');
  await expect(tuan.getByRole('button', { name: 'Xong việc' })).toBeEnabled();
  await expect(page.getByRole('button', { name: 'Về', exact: true })).toHaveCount(0);

  await tuan.getByRole('button', { name: 'Việc khác của Tuấn' }).click();
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
  await tuan.getByRole('button', { name: 'Bấm nhầm, chưa vào làm' }).click();
  await expect(tuan.getByRole('button', { name: 'Vào làm' })).toBeVisible();
});

test('mất sóng vẫn chấm được, có sóng thì tự gửi đúng giờ cũ', async ({ page }) => {
  await mockDay(page);
  let isOffline = true;
  const times: string[] = [];
  await page.route(`${API}/entries`, (route) => {
    if (isOffline) return route.abort();
    times.push((route.request().postDataJSON() as { checkInAt: string }).checkInAt);
    return route.fallback();
  });
  await page.goto('/labor/attendance/get-list');
  const tuan = page.getByRole('listitem').filter({ hasText: 'Tuấn' });
  await tuan.getByRole('button', { name: 'Vào làm' }).click();

  await expect(page.getByRole('status')).toContainText('1 lượt Vào làm chưa gửi được');
  await expect(tuan).toContainText('chờ gửi');
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);

  isOffline = false;
  await page.clock.fastForward('00:30:00');
  await expect(page.getByRole('status')).toHaveCount(0);
  await expect(tuan.getByRole('button', { name: 'Xong việc' })).toBeEnabled();
  expect(times).toHaveLength(1);
  expect(times[0]).toMatch(/^2026-12-14T23:4\d:/);
});

test('app mở qua đêm thì sáng ra tự sang ngày mới', async ({ page }) => {
  await mockDay(page);
  await page.goto('/labor/attendance/get-list');
  await expect(page.getByText('Hôm nay, Thứ Ba, 15 tháng 12')).toBeVisible();

  await page.clock.fastForward('24:00:00');

  await expect(page.getByText('Hôm nay, Thứ Tư, 16 tháng 12')).toBeVisible();
});

test('tổ trưởng không thấy lối vào tiền khoán', async ({ page }) => {
  const all = { view: true, create: true, update: true, delete: true };
  await mockSession(page, { ...ADMIN, permissions: { 'labor.attendance': all } });
  await mockDay(page);
  await page.goto('/');

  await expect(page).toHaveURL('/labor/attendance/get-list');
  await expect(page.getByText('Tuấn')).toBeVisible();
  await expect(page.getByRole('link', { name: 'Tiền công' })).toHaveCount(0);
  await expect(page.getByText('Chưa có giá')).toHaveCount(0);
  await expect(page.getByRole('heading', { name: 'Người làm tháng' })).toHaveCount(0);

  // Thêm người thì chỉ chọn tên, không có ô tiền
  await page.goto('/labor/attendance/process');
  await expect(page.getByRole('link', { name: 'Người làm tháng' })).toHaveCount(0);
  await page.getByRole('button', { name: /^Tuấn/ }).click();
  await expect(page.getByRole('button', { name: 'Tuấn', pressed: true })).toBeVisible();
  await expect(page.getByPlaceholder(/^Tiền khoán/)).toHaveCount(0);

  // Gõ thẳng đường dẫn cũng không vào được
  await page.goto('/labor/work-orders/get-list');
  await expect(page).toHaveURL('/settings/menu/main');
});

test('sửa tên thợ gõ sai', async ({ page }) => {
  await mockDay(page);
  await page.route(`${API}/workers`, (route) =>
    route.fulfill({ json: [{ id: 'worker-1', name: 'Tuan', isActive: true }] }),
  );
  await page.route(`${API}/workers/worker-1`, (route) => route.fulfill({ json: {} }));
  await page.goto('/labor/attendance/get-list');
  await page.getByRole('link', { name: 'Tên thợ' }).click();

  await page.getByRole('button', { name: 'Sửa tên' }).click();
  await page.getByLabel('Tên thợ').fill('Tuấn');
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
  const saving = page.waitForRequest(`${API}/workers/worker-1`);
  await page.getByRole('button', { name: 'Lưu' }).click();
  expect((await saving).postDataJSON()).toEqual({ name: 'Tuấn', isActive: true });
});

test('xong việc: cắt cỏ báo xong luôn, bón phân phải nhập lượng đã dùng', async ({ page }) => {
  const items = await mockDay(page);
  items.forEach((item) => (item.startedOn = item.startDate));
  await page.route(`${API}/work-1/finish-question`, (route) =>
    route.fulfill({ json: { kind: 'mowing', supplies: null, planned: [], lastSprays: [] } }),
  );
  const supply = {
    category: 'fertilizer',
    unit: 'kg',
    quarantineDays: null,
    moaGroups: [],
    photoAt: null,
  };
  await page.route(`${API}/work-2/finish-question`, (route) =>
    route.fulfill({
      json: {
        kind: 'fertilizing',
        supplies: [{ ...supply, id: 'npk', name: 'Phân NPK', quantity: '100.000' }],
        planned: [],
        lastSprays: [],
      },
    }),
  );
  const sent: object[] = [];
  let isShort = true;
  await page.route(`${API}/*/done`, (route) => {
    sent.push(route.request().postDataJSON() as object);
    const isRejected = isShort && sent.length === 2;
    isShort = !isRejected && isShort;
    return isRejected
      ? route.fulfill({ status: 422, json: { message: 'Phân NPK: trong kho chỉ còn 100 kg' } })
      : route.fulfill({ status: 204 });
  });
  await page.goto('/labor/attendance/get-list');

  const tuan = page.getByRole('listitem').filter({ hasText: 'Tuấn' });
  await tuan.getByRole('button', { name: 'Xong việc' }).click();
  await expect.poll(() => sent).toEqual([{ isDone: true }]);

  const an = page.getByRole('listitem').filter({ hasText: /\bAn\b/ });
  await an.getByRole('button', { name: 'Xong việc' }).click();
  await expect(an.getByText('Đã dùng bao nhiêu phân thuốc?')).toBeVisible();
  // Phân thì không hỏi ngày cách ly
  await expect(an.getByLabel('Số ngày cách ly')).toHaveCount(0);
  const save = an.getByRole('button', { name: 'Lưu, xong việc' });
  await save.click();
  await expect(an.getByText('Không được để trống').first()).toBeVisible();
  expect(sent).toHaveLength(1);
  await an.getByLabel('Tên vật tư').selectOption('npk');
  await an.getByLabel('Số lượng (kg)').fill('120');
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);

  // Kho không đủ thì báo ngay tại ô nhập, sửa rồi lưu lại
  await save.click();
  await expect(an.getByRole('alert')).toContainText('trong kho chỉ còn 100 kg');
  await an.getByLabel('Số lượng (kg)').fill('12,5');
  await save.click();
  await expect(save).toHaveCount(0);
  expect(sent[2]).toEqual({
    isDone: true,
    suppliesUsed: { quarantineDays: null, supplies: [{ supplyId: 'npk', quantity: '12.5' }] },
  });
});

test('xong việc có vật tư mang theo: điền sẵn lượng dự kiến, sửa rồi mới trừ kho', async ({
  page,
}) => {
  const items = await mockDay(page);
  items.forEach((item) => (item.startedOn = item.startDate));
  await page.route(`${API}/work-1/finish-question`, (route) =>
    route.fulfill({
      json: {
        kind: 'spraying',
        supplies: OPTIONS.supplies,
        planned: [PLANNED],
        lastSprays: OPTIONS.lastSprays,
      },
    }),
  );
  await page.route(`${API}/work-1/done`, (route) => route.fulfill({ status: 204 }));
  await page.goto('/labor/attendance/get-list');
  const tuan = page.getByRole('listitem').filter({ hasText: 'Tuấn' });
  await tuan.getByRole('button', { name: 'Xong việc' }).click();

  await expect(tuan.getByLabel('Số lượng (chai)')).toHaveValue('2,5');
  await expect(tuan.getByLabel('Số ngày cách ly')).toHaveValue('7');
  await expect(tuan.getByText('Trùng nhóm IRAC 4A')).toBeVisible();
  await tuan.getByLabel('Số lượng (chai)').fill('3');
  const saving = page.waitForRequest(`${API}/work-1/done`);
  await tuan.getByRole('button', { name: 'Lưu, xong việc' }).click();
  expect((await saving).postDataJSON()).toEqual({
    isDone: true,
    suppliesUsed: { quarantineDays: 7, supplies: [{ supplyId: 'supply-1', quantity: '3' }] },
  });
});
