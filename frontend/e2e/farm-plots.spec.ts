import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

import { horizontalOverflow, mockSession } from './session';

const PLOT = {
  id: 'plot-1',
  treeCount: null,
  plantingYear: null,
  plantingMonth: null,
  age: null,
  isActive: true,
};
const HILL = {
  id: 'hill-1',
  name: 'Đồi 1',
  areaHa: '2.500',
  plots: [PLOT],
  missingTotal: 0,
  lastLog: null as { kind: string; note: string; doneOn: string } | null,
};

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
  // Cẩm nang muốn xem thì tự mở, không đặt ở thẻ đồi (Hy chốt 30/12/2026)
  await expect(page.locator('main').getByRole('link', { name: /Cẩm nang/ })).toHaveCount(0);
  // Hy bỏ phần lô 28/12/2026
  await expect(page.locator('main')).not.toContainText(/lô/i);
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);

  await page.getByRole('link', { name: 'Thêm đồi' }).click();
  await page.getByLabel('Tên đồi').fill('Đồi 6');
  await page.getByLabel('Diện tích (ha)').fill('0,75');
  // Có tháng thì phải có năm, và không được ở tương lai
  await page.getByLabel('Tháng trồng').selectOption('6');
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page.getByText('Có tháng trồng thì phải ghi năm trồng')).toBeVisible();
  await page.getByRole('spinbutton', { name: 'Năm trồng' }).fill('2199');
  await expect(page.getByText('Tháng trồng không được sau tháng này')).toBeVisible();
  await page.getByRole('spinbutton', { name: 'Năm trồng' }).fill('2024');
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);

  const saving = page.waitForRequest((request) => request.method() === 'POST');
  await page.getByRole('button', { name: 'Lưu' }).click();
  expect((await saving).postDataJSON()).toEqual({
    name: 'Đồi 6',
    areaHa: '0.75',
    treeCount: null,
    plantingYear: 2024,
    plantingMonth: 6,
    isActive: true,
  });
  await expect(page).toHaveURL('/farm/plots/get-list');
});

test('đổi tên đồi, để trống diện tích', async ({ page }) => {
  await page.route('**/api/farm/plots/hills/hill-1', (route) => route.fulfill({ json: HILL }));
  await page.goto('/farm/plots/get-list');
  // Tên đồi phải trông như nút bấm: có nền, bo tròn, có hình cây bút, đủ cao cho ngón tay
  const name = page.getByRole('link', { name: 'Đồi 1', exact: true });
  await expect(name).not.toHaveCSS('background-color', 'rgba(0, 0, 0, 0)');
  await expect(name).not.toHaveCSS('border-radius', '0px');
  await expect(name.locator('app-icon')).toBeVisible();
  expect((await name.boundingBox())?.height).toBeGreaterThanOrEqual(40);
  await name.click();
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
    plantingMonth: null,
    isActive: true,
  });
});

test('số cây và tuổi cây to nhất, ô Chưa ghi bấm vào là sửa đồi', async ({ page }) => {
  const bare = { ...HILL, areaHa: null };
  const age = { yearNumber: 3, years: 2, months: 6 };
  const plot = { ...PLOT, id: 'plot-2', treeCount: 200, plantingYear: 2024, plantingMonth: 6, age };
  const grown = { ...HILL, id: 'hill-2', name: 'Đồi 2', plots: [plot] };
  const forest = {
    ...HILL,
    id: 'hill-5',
    name: 'Đồi 5',
    areaHa: null,
    plots: [{ ...PLOT, id: 'plot-5', isActive: false }],
  };
  await page.route('**/api/farm/plots', (route) => route.fulfill({ json: [bare, grown, forest] }));

  for (const label of ['Số cây Đồi 1: Chưa ghi', 'Tuổi cây Đồi 1: Chưa ghi']) {
    await page.goto('/farm/plots/get-list');
    await page.getByRole('link', { name: label }).click();
    await expect(page).toHaveURL('/farm/plots/process/hill-1');
  }

  await page.goto('/farm/plots/get-list');
  await expect(page.getByText('2,5 ha, trồng 6/2024')).toBeVisible();
  await expect(page.getByText('Đủ cây')).toBeVisible();
  await expect(page.getByText('2 năm 6 tháng')).toBeVisible();
  await expect(page.getByText('Chưa ghi số cây và ngày trồng.')).toBeVisible();
  // Tuổi cây chỉ để xem, không mở đi đâu
  await expect(page.getByText('Năm thứ 3')).toBeVisible();
  await expect(page.getByRole('link', { name: 'Năm thứ 3' })).toHaveCount(0);
  const size = (text: string) =>
    page
      .getByText(text, { exact: true })
      .evaluate((node) => parseFloat(getComputedStyle(node).fontSize));
  expect(await size('Năm thứ 3')).toBeGreaterThan(await size('Đồi 2'));
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
});

test('nhật ký gần nhất ở thẻ đồi mở đúng nhật ký của đồi đó', async ({ page }) => {
  const lastLog = { kind: 'spraying', note: '', doneOn: '2026-12-30' };
  await page.route('**/api/farm/plots', (route) => route.fulfill({ json: [{ ...HILL, lastLog }] }));
  await page.route('**/api/farm/farm-logs/options', (route) =>
    route.fulfill({ json: { plots: [{ id: 'plot-1', name: 'Lô 1', hillName: 'Đồi 1' }] } }),
  );
  await page.goto('/farm/plots/get-list');
  const loading = page.waitForRequest(/farm-logs\?.*plotId=plot-1/);
  await page.getByRole('link', { name: /Nhật ký gần nhất.*Phun thuốc, 30\/12/ }).click();
  await loading;
  await expect(page.getByRole('combobox')).toHaveValue('plot-1');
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
            startedOn: '2026-12-15',
          },
          { ...work, id: 'w2', workerName: 'Bình', taskName: 'Cắt cỏ', startedOn: null },
        ],
        staff: [
          { id: 's1', name: 'Người A', plotId: 'plot-1', kind: 'other', note: 'Sửa máy bơm' },
        ],
      },
    }),
  );
  await page.goto('/farm/plots/get-list');

  const today = page.getByRole('region', { name: 'Hôm nay Đồi 1' });
  // Mỗi việc một dòng, tên người ghi cạnh nhau. Có người đã vào làm thì việc đang làm
  await expect(today).toContainText(/Cắt cỏ, An, Bình\s*Đang làm/);
  await expect(today).toContainText(/Sửa máy bơm, Người A\s*Đang làm/);
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
});

test('sổ cây: ghi cây chết, xóa dòng ghi sai, mất sóng vẫn một mã', async ({ page }) => {
  const dead = {
    id: 'change-1',
    kind: 'dead',
    quantity: 5,
    changedOn: '2026-12-20',
    note: 'Úng nước',
    place: '',
    hasPhoto: false,
    missing: 0,
    createdByName: 'Quản trị',
  };
  let isDeleted = false;
  const plot = { ...PLOT, treeCount: 175 };
  await page.route('**/api/farm/plots', (route) =>
    route.fulfill({ json: [{ ...HILL, plots: [plot] }] }),
  );
  await page.route('**/api/farm/plots/plot-1/trees', (route) =>
    route.fulfill({
      json: {
        hillName: 'Đồi 1',
        treeCount: isDeleted ? 180 : 175,
        deadTotal: isDeleted ? 0 : 5,
        replantedTotal: 0,
        missingTotal: 0,
        missing: [],
        changes: isDeleted ? [] : [dead],
      },
    }),
  );
  const sent: Record<string, unknown>[] = [];
  await page.route('**/api/farm/plots/tree-changes', (route) => {
    sent.push(route.request().postDataJSON() as Record<string, unknown>);
    return sent.length === 1 ? route.abort() : route.fulfill({ status: 201 });
  });
  await page.route('**/api/farm/plots/tree-changes/change-1', (route) => {
    isDeleted = true;
    return route.fulfill({ status: 204 });
  });
  await page.goto('/farm/plots/get-list');
  await page.getByRole('link', { name: 'Số cây Đồi 1: 175 cây' }).click();
  await expect(page.getByRole('heading', { name: 'Sổ cây Đồi 1' })).toBeVisible();
  await expect(page.getByText('−5')).toBeVisible();

  await page.getByRole('button', { name: 'Trồng dặm' }).click();
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page.getByText('Không được để trống')).toBeVisible();
  await page.getByLabel('Bao nhiêu cây').fill('3');
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page.getByRole('alert')).toBeVisible();
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page.getByLabel('Bao nhiêu cây')).toHaveValue('');
  expect(sent[1]).toMatchObject({ plotId: 'plot-1', kind: 'replanted', quantity: 3 });
  expect(sent[1]['requestId']).toBe(sent[0]['requestId']);

  await page.getByRole('button', { name: 'Xóa' }).click();
  await page.getByRole('button', { name: 'Xóa, trả lại số cây' }).click();
  await expect(page.getByText('180')).toBeVisible();
});

test('sổ cây: thấy chỗ cây chết chưa dặm, bấm Đã dặm rồi Lưu', async ({ page }) => {
  const dead = {
    id: 'dead-1',
    kind: 'dead',
    quantity: 3,
    changedOn: '2026-12-20',
    note: 'Đổ do gió',
    place: 'Hàng 3 cây 12',
    hasPhoto: true,
    missing: 2,
    createdByName: 'Quản trị',
  };
  await page.route('**/api/farm/plots', (route) =>
    route.fulfill({ json: [{ ...HILL, plots: [{ ...PLOT, treeCount: 175 }], missingTotal: 2 }] }),
  );
  await page.route('**/api/farm/plots/plot-1/trees', (route) =>
    route.fulfill({
      json: {
        hillName: 'Đồi 1',
        treeCount: 175,
        deadTotal: 3,
        replantedTotal: 1,
        missingTotal: 2,
        missing: [dead],
        changes: [dead],
      },
    }),
  );
  await page.route('**/api/farm/plots/tree-changes/dead-1/photo', (route) =>
    route.fulfill({ path: 'public/icons/icon-192x192.png', contentType: 'image/png' }),
  );
  const sent: Record<string, unknown>[] = [];
  await page.route('**/api/farm/plots/tree-changes', (route) => {
    sent.push(route.request().postDataJSON() as Record<string, unknown>);
    return route.fulfill({ status: 201 });
  });

  // Thẻ đồi báo còn thiếu mấy cây
  await page.goto('/farm/plots/get-list');
  await expect(page.getByText('Cần dặm 2')).toBeVisible();
  await page.getByRole('link', { name: 'Số cây Đồi 1: 175 cây' }).click();

  // Danh sách chỗ chưa dặm, có ảnh để tìm
  const missing = page.getByRole('region', { name: 'Cây chết chưa dặm' });
  await expect(missing).toContainText(/Hàng 3 cây 12.*Thiếu 2.*20\/12\/2026.*Đổ do gió/);
  await missing.getByRole('button', { name: 'Xem ảnh' }).click();
  await expect(missing.getByRole('img', { name: 'Ảnh cây chết' })).toBeVisible();

  // Bấm Đã dặm thì form điền sẵn chỗ và số cây
  await missing.getByRole('button', { name: 'Đã dặm' }).click();
  await expect(page.getByLabel('Dặm vào chỗ nào')).toHaveValue('dead-1');
  await expect(page.getByLabel('Bao nhiêu cây')).toHaveValue('2');
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page.getByLabel('Bao nhiêu cây')).toHaveValue('');
  expect(sent[0]).toMatchObject({ kind: 'replanted', quantity: 2, deadChangeId: 'dead-1' });

  // Trồng dặm mà chưa chọn chỗ thì nhắc
  await page.getByLabel('Bao nhiêu cây').fill('1');
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page.getByRole('alert').filter({ hasText: 'Chọn chỗ đã dặm' })).toBeVisible();
  await page.getByLabel('Dặm vào chỗ nào').selectOption('Trồng thêm chỗ khác');
  await page.getByLabel('Bao nhiêu cây').fill('1');
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect.poll(() => sent.length).toBe(2);
  expect(sent[1]).toMatchObject({ kind: 'replanted', quantity: 1, deadChangeId: null });

  // Cây chết thì ghi vị trí
  await page.getByRole('button', { name: 'Cây chết', exact: true }).click();
  await page.getByLabel('Vị trí cây').fill('Hàng 5 cây 1');
  await page.getByLabel('Bao nhiêu cây').fill('1');
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect.poll(() => sent.length).toBe(3);
  expect(sent[2]).toMatchObject({ kind: 'dead', place: 'Hàng 5 cây 1', deadChangeId: null });
});
