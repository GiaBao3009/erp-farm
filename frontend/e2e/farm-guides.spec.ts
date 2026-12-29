import AxeBuilder from '@axe-core/playwright';
import { expect, Page, test } from '@playwright/test';

import { EMPTY_DASHBOARD, horizontalOverflow, mockSession } from './session';

const SCREEN = '/farm/guides/get-list';
const GUIDE = {
  stages: [
    { id: 'young', name: 'Cây con năm 1', treeGroup: 'young' },
    { id: 'recover', name: 'Phục hồi sau thu hoạch', treeGroup: 'fruiting' },
    { id: 'flower', name: 'Ra hoa', treeGroup: 'fruiting' },
  ],
  tasks: [
    { id: 'prune', stageId: 'recover', name: 'Tỉa cành', kind: 'pruning', note: 'Bỏ cành yếu.' },
    { id: 'lime', stageId: 'recover', name: 'Bón vôi', kind: 'fertilizing', note: '' },
    { id: 'npk', stageId: 'recover', name: 'Bón NPK', kind: 'fertilizing', note: '' },
  ],
  hills: [
    {
      hillId: 'hill-1',
      hillName: 'Đồi 1',
      stageId: 'recover',
      startedOn: '2026-12-01',
      isByAge: false,
      age: null,
    },
    {
      hillId: 'hill-2',
      hillName: 'Đồi 2',
      stageId: null,
      startedOn: null,
      isByAge: false,
      age: null,
    },
  ],
  progress: [
    { hillId: 'hill-1', taskId: 'prune', doneCount: 0, lastDoneOn: null, isAssigned: false },
    { hillId: 'hill-1', taskId: 'lime', doneCount: 2, lastDoneOn: '2026-12-23', isAssigned: false },
    { hillId: 'hill-1', taskId: 'npk', doneCount: 0, lastDoneOn: null, isAssigned: true },
  ],
};

async function openGuide(page: Page, path = SCREEN): Promise<void> {
  await mockSession(page);
  await page.route('**/api/farm/guides', (route) => route.fulfill({ json: GUIDE }));
  await page.route('**/api/labor/attendance/options', (route) =>
    route.fulfill({
      json: {
        workers: [],
        tasks: [],
        plots: [{ id: 'plot-1', name: '', hillId: 'hill-1', hillName: 'Đồi 1', isActive: true }],
      },
    }),
  );
  await page.goto(path);
}

test('xem việc nên làm của đồi, việc nào đã làm, đã giao', async ({ page }) => {
  await openGuide(page);
  const tasks = page.locator('.task');

  await expect(page.locator('.stage')).toContainText('Phục hồi sau thu hoạch');
  await expect(page.locator('.stage')).toContainText('Giai đoạn sau: Ra hoa');
  await expect(tasks.nth(0)).toContainText('Chưa làm trong giai đoạn này');
  await expect(tasks.nth(1)).toContainText('Đã làm 2 lần, gần nhất 23/12');
  await expect(tasks.nth(2)).toContainText('Đã giao, chưa xong');
  // Đã giao rồi thì không giao lần nữa
  await expect(tasks.nth(2).getByRole('link', { name: 'Giao' })).toHaveCount(0);
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);

  // Đồi chưa chọn giai đoạn
  await page.getByRole('link', { name: 'Đồi 2' }).click();
  await expect(page.locator('.stage')).toContainText('Chưa chọn');
  await expect(tasks).toHaveCount(0);
});

test('bấm Giao việc thì có sẵn đồi, tên và loại việc', async ({ page }) => {
  await openGuide(page);
  await page.locator('.task').first().getByRole('link', { name: 'Giao việc' }).click();

  await expect(page.getByRole('combobox', { name: 'Làm ở đồi nào' })).toHaveValue('plot-1');
  await expect(page).toHaveURL(/taskKind=pruning/);
  const values = await page
    .locator('form input, form select')
    .evaluateAll((fields) => fields.map((field) => (field as HTMLInputElement).value));
  expect(values).toEqual(expect.arrayContaining(['Tỉa cành', 'pruning', 'plot-1']));
});

test('đổi giai đoạn: chọn sẵn giai đoạn kế tiếp', async ({ page }) => {
  await openGuide(page);
  const saved = page.waitForRequest((request) => request.method() === 'PUT');
  await page.route('**/api/farm/guides/hills/hill-1', (route) => route.fulfill({ status: 204 }));

  await page.getByRole('link', { name: 'Đổi giai đoạn' }).click();
  await expect(page.getByRole('radio', { name: 'Ra hoa' })).toBeChecked();
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  await page.getByRole('radio', { name: 'Cây con năm 1' }).check();
  await page.getByRole('button', { name: 'Lưu' }).click();

  expect((await saved).postDataJSON()).toMatchObject({ stageId: 'young' });
  await expect(page).toHaveURL(`${SCREEN}?hillId=hill-1`);
});

test('thêm, sửa, xóa việc trong cẩm nang', async ({ page }) => {
  await openGuide(page);
  await page.route('**/api/farm/guides/tasks', (route) => route.fulfill({ status: 201, json: {} }));
  await page.route('**/api/farm/guides/tasks/prune', (route) => route.fulfill({ status: 204 }));

  // Thêm: giai đoạn đã chọn sẵn
  await page.getByRole('link', { name: 'Thêm việc' }).click();
  await page.getByLabel('Tên việc').fill('Treo đèn');
  await page.getByLabel('Loại việc').selectOption('other');
  const created = page.waitForRequest((request) => request.method() === 'POST');
  await page.getByRole('button', { name: 'Lưu' }).click();
  expect((await created).postDataJSON()).toEqual({
    stageId: 'recover',
    name: 'Treo đèn',
    kind: 'other',
    note: '',
  });

  // Mở việc cũ thì thấy nội dung đã lưu, rồi xóa
  await page.getByRole('link', { name: 'Tỉa cành' }).click();
  await expect(page.getByLabel('Hướng dẫn')).toHaveValue('Bỏ cành yếu.');
  const deleted = page.waitForRequest((request) => request.method() === 'DELETE');
  await page.getByRole('button', { name: 'Xóa việc này' }).click();
  await page.getByRole('button', { name: 'Xóa', exact: true }).click();
  await deleted;
  await expect(page).toHaveURL(SCREEN);
});

test('Tổng quan trên điện thoại gợi ý việc nên làm', async ({ page, isMobile }) => {
  test.skip(!isMobile, 'Máy tính không có khối này');
  await openGuide(page, '/login');
  const suggestion = {
    hillId: 'hill-1',
    hillName: 'Đồi 1',
    stageName: 'Phục hồi sau thu hoạch',
    taskName: 'Tỉa cành',
    kind: 'pruning',
  };
  await page.route('**/api/overview/dashboard', (route) =>
    route.fulfill({ json: { ...EMPTY_DASHBOARD, suggestions: [suggestion] } }),
  );
  await page.goto('/overview/dashboard/main');
  const box = page.locator('.suggestions');
  await expect(box).toContainText('Đồi 1: Tỉa cành');
  await box.getByRole('link', { name: 'Giao việc' }).click();
  await expect(page).toHaveURL(/taskName=T%E1%BB%89a/);
});

test('biết tháng trồng: hiện tuổi cây, giai đoạn cây con do app chọn', async ({ page }) => {
  await openGuide(page);
  const hill = {
    ...GUIDE.hills[1],
    stageId: 'young',
    startedOn: '2026-06-01',
    isByAge: true,
    age: { yearNumber: 1, years: 0, months: 6 },
  };
  await page.route('**/api/farm/guides', (route) =>
    route.fulfill({ json: { ...GUIDE, hills: [hill] } }),
  );
  await page.goto(SCREEN);

  await expect(page.locator('.stage')).toContainText('Cây con năm 1');
  await expect(page.locator('.stage')).toContainText('Cây được 6 tháng, đang năm thứ 1');
  await expect(page.locator('.stage')).toContainText('App tự chọn giai đoạn theo tháng trồng');
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);

  await page.getByRole('link', { name: 'Đổi giai đoạn' }).click();
  await expect(page.getByRole('radio', { name: 'Cây con năm 1' })).toBeChecked();
  await expect(page.getByRole('radio', { name: 'Ra hoa' })).toBeVisible();
});

test('cây đã qua năm thứ 4: nhắc chọn giai đoạn cho trái', async ({ page }) => {
  await openGuide(page);
  const hill = { ...GUIDE.hills[1], age: { yearNumber: 5, years: 4, months: 0 } };
  await page.route('**/api/farm/guides', (route) =>
    route.fulfill({ json: { ...GUIDE, hills: [hill] } }),
  );
  await page.goto(SCREEN);
  await expect(page.locator('.stage')).toContainText('Cây đã qua năm thứ 4');

  await page.getByRole('link', { name: 'Chọn giai đoạn' }).click();
  await expect(page.getByRole('radio', { name: 'Phục hồi sau thu hoạch' })).toBeVisible();
  await expect(page.getByRole('radio', { name: 'Cây con năm 1' })).toHaveCount(0);
});
