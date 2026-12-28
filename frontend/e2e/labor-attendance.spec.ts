import AxeBuilder from '@axe-core/playwright';
import { expect, Page, test } from '@playwright/test';

import { ADMIN, horizontalOverflow, mockSession } from './session';

const API = '**/api/labor/attendance';
// 6 giờ 40 sáng ngày 15/12/2026 giờ Việt Nam
const NOW = new Date('2026-12-14T23:40:00Z');

interface Entry {
  id: string;
  checkOutAt: string | null;
}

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
  entries: [] as Entry[],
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

// BE giả giữ giờ vào, giờ về để thử cả luồng trong ngày
async function mockDay(page: Page) {
  const items = [ITEM, LATE].map((item) => ({ ...item, entries: [] as Entry[] }));
  await page.route(`${API}?*`, (route) => route.fulfill({ json: items }));
  await page.route(`${API}/options`, (route) => route.fulfill({ json: OPTIONS }));
  await page.route(`${API}/entries`, (route) => {
    const body = route.request().postDataJSON() as { workOrderId: string; checkOutAt?: string };
    const entry = {
      workDate: '2026-12-15',
      checkOutAt: null,
      isTimeEdited: false,
      ...(body as object),
    } as unknown as Entry;
    items.find((item) => item.id === body.workOrderId)?.entries.push(entry);
    return route.fulfill({ status: 201, json: entry });
  });
  await page.route(`${API}/entries/check-out`, (route) => {
    const { ids, checkOutAt } = route.request().postDataJSON() as {
      ids: string[];
      checkOutAt: string;
    };
    const entries = items.flatMap((item) => item.entries).filter(({ id }) => ids.includes(id));
    entries.forEach((entry) => (entry.checkOutAt ??= checkOutAt));
    return route.fulfill({ json: entries });
  });
  return items;
}

test.beforeEach(async ({ page }) => {
  await mockSession(page);
  await page.clock.install({ time: NOW });
});

test('thêm nhiều người cùng một việc, mỗi người một dòng', async ({ page }) => {
  await mockDay(page);
  await page.route(API, (route) => route.fulfill({ status: 201 }));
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
  await page.route(`${API}?*`, (route) => route.fulfill({ json: [old] }));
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
  await page.route(API, (route) => route.fulfill({ status: 201 }));
  await page.goto('/labor/attendance/get-list');
  await expect(page.getByText('2,5 chai')).toBeVisible();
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

test('vào làm, về, quay lại làm, rồi tất cả về', async ({ page }) => {
  await mockDay(page);
  await page.goto('/labor/attendance/get-list');
  await expect(page.getByLabel('Ngày', { exact: true })).toHaveValue('2026-12-15');

  // Mỗi dòng đủ: làm gì, ở đâu, từ ngày tới ngày. Người trễ hạn đứng đầu
  const tuan = page.getByRole('listitem').filter({ hasText: 'Tuấn' });
  const an = page.getByRole('listitem').filter({ hasText: /\bAn\b/ });
  await expect(tuan).toContainText('Cắt cỏ');
  await expect(tuan).toContainText('Đồi 1');
  await expect(tuan).toContainText('14/12 – 16/12/2026');
  await expect(an).toContainText('Trễ hạn');
  await expect(page.getByRole('listitem').first()).toContainText('Bón phân');

  // Giờ gửi đi là giờ lúc bấm
  const sending = page.waitForRequest(`${API}/entries`);
  await tuan.getByRole('button', { name: 'Vào làm' }).click();
  const sent = (await sending).postDataJSON() as { checkInAt: string };
  expect(sent.checkInAt).toMatch(/^2026-12-14T23:4\d:/);
  await expect(tuan).toContainText('06:40 – đang làm');

  await page.clock.fastForward('04:50:00');
  await tuan.getByRole('button', { name: 'Về', exact: true }).click();
  await expect(tuan).toContainText('06:40 – 11:30');

  await page.clock.fastForward('01:30:00');
  await tuan.getByRole('button', { name: 'Quay lại làm' }).click();
  await expect(tuan).toContainText('13:00 – đang làm');
  await an.getByRole('button', { name: 'Vào làm' }).click();
  await expect(an).toContainText('13:00 – đang làm');
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);

  await page.clock.fastForward('04:00:00');
  await page.getByRole('button', { name: 'Tất cả về (2)' }).click();
  await page.getByRole('button', { name: 'Đúng, tất cả về' }).click();
  await expect(tuan).toContainText('13:00 – 17:00');
  await expect(an).toContainText('13:00 – 17:00');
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

  await expect(page.getByRole('status')).toContainText('1 lượt chấm chưa gửi được');
  await expect(tuan).toContainText('chờ gửi');
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);

  isOffline = false;
  await page.clock.fastForward('00:30:00');
  await expect(page.getByRole('status')).toHaveCount(0);
  await expect(tuan).toContainText('06:40 – đang làm');
  expect(times).toHaveLength(1);
  expect(times[0]).toMatch(/^2026-12-14T23:4\d:/);
});

test('đổi giữa cột và danh sách, bấm vào làm thì người đó sang cột Đang làm', async ({ page }) => {
  await mockDay(page);
  await page.goto('/labor/attendance/get-list');

  // Máy tính mở ra là chia cột, điện thoại mở ra là danh sách
  const board = page.getByRole('button', { name: 'Theo cột', exact: true });
  const isWide = (page.viewportSize()?.width ?? 0) >= 768;
  await expect(board).toHaveAttribute('aria-pressed', String(isWide));

  await board.click();
  const working = page.locator('section').filter({
    has: page.getByRole('heading', { name: 'Đang làm' }),
  });
  await expect(working.getByText('Tuấn')).toHaveCount(0);
  const tuan = page.getByRole('listitem').filter({ hasText: 'Tuấn' });
  await tuan.getByRole('button', { name: 'Vào làm' }).click();
  await expect(working.getByText('Tuấn')).toBeVisible();
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);

  // Mở lại vẫn giữ cách xem đã chọn
  await page.getByRole('button', { name: 'Danh sách', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Đang làm' })).toHaveCount(0);
  await page.reload();
  await expect(board).toHaveAttribute('aria-pressed', 'false');
});

test('danh sách trên máy tính là bảng thẳng cột, điện thoại là thẻ', async ({ page }) => {
  await mockDay(page);
  await page.goto('/labor/attendance/get-list');
  await page.getByRole('button', { name: 'Danh sách', exact: true }).click();

  const header = page.getByText('Từ ngày, đến ngày');
  const dates = page.getByText('14/12 – 16/12/2026');
  await expect(dates).toBeVisible();
  if ((page.viewportSize()?.width ?? 0) < 1280) {
    await expect(header).toBeHidden();
    return;
  }
  await expect(header).toBeVisible();
  const [headerBox, datesBox] = [await header.boundingBox(), await dates.boundingBox()];
  expect(Math.abs((headerBox?.x ?? 0) - (datesBox?.x ?? 99))).toBeLessThan(2);
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
});

test('bấm mũi tên để sang ngày trước, ngày sau', async ({ page }) => {
  await mockDay(page);
  await page.goto('/labor/attendance/get-list');
  const date = page.getByLabel('Ngày', { exact: true });

  await page.getByRole('button', { name: 'Ngày trước' }).click();
  await expect(date).toHaveValue('2026-12-14');
  await page.getByRole('button', { name: 'Hôm nay' }).click();
  await page.getByRole('button', { name: 'Ngày sau' }).click();
  await expect(date).toHaveValue('2026-12-16');
});

test('app mở qua đêm thì sáng ra tự sang ngày mới', async ({ page }) => {
  await mockDay(page);
  await page.goto('/labor/attendance/get-list');
  await expect(page.getByLabel('Ngày', { exact: true })).toHaveValue('2026-12-15');

  await page.clock.fastForward('24:00:00');

  await expect(page.getByLabel('Ngày', { exact: true })).toHaveValue('2026-12-16');
});

test('xem ngày cũ và ghi bù giờ cho người quên chấm', async ({ page }) => {
  await mockDay(page);
  await page.goto('/labor/attendance/get-list');
  await page.getByLabel('Ngày', { exact: true }).fill('2026-12-14');
  const tuan = page.getByRole('listitem').filter({ hasText: 'Tuấn' });
  await expect(tuan.getByRole('button', { name: 'Vào làm' })).toHaveCount(0);

  await tuan.getByRole('button', { name: 'Ghi bù giờ' }).click();
  await tuan.getByLabel('Giờ vào').fill('07:00');
  await tuan.getByLabel('Giờ về').fill('06:00');
  await tuan.getByRole('button', { name: 'Lưu' }).click();
  await expect(tuan.getByText('Phải sau giờ vào')).toBeVisible();
  await tuan.getByLabel('Giờ về').fill('16:30');

  const saving = page.waitForRequest(`${API}/entries`);
  await tuan.getByRole('button', { name: 'Lưu' }).click();
  expect((await saving).postDataJSON()).toMatchObject({
    workOrderId: 'work-1',
    checkInAt: '2026-12-14T00:00:00.000Z',
    checkOutAt: '2026-12-14T09:30:00.000Z',
    isManual: true,
  });
  await expect(tuan.getByLabel('Giờ vào')).toHaveCount(0);
});

test('tổ trưởng không thấy lối vào tiền khoán', async ({ page }) => {
  const all = { view: true, create: true, update: true, delete: true };
  await mockSession(page, { ...ADMIN, permissions: { 'labor.attendance': all } });
  await mockDay(page);
  await page.goto('/');

  await expect(page).toHaveURL('/labor/attendance/get-list');
  await expect(page.getByText('Tuấn')).toBeVisible();
  await expect(page.getByRole('link', { name: 'Tiền khoán' })).toHaveCount(0);

  // Thêm người thì chỉ chọn tên, không có ô tiền
  await page.goto('/labor/attendance/process');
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
  await mockDay(page);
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
  await mockDay(page);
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
