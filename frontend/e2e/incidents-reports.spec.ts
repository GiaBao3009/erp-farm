import AxeBuilder from '@axe-core/playwright';
import { expect, Page, test } from '@playwright/test';

import { ADMIN, horizontalOverflow, mockSession } from './session';

const API = '**/api/incidents/reports';
const BROKEN_PIPE = {
  id: 'incident-1',
  description: 'Ống nước đồi 3 bị vỡ',
  hillName: 'Đồi 3',
  thumbnail: null,
  createdByName: 'Quản trị',
  createdAt: '2026-12-28T01:15:00Z',
  resolvedByName: null as string | null,
  resolvedAt: null as string | null,
  resolutionNote: '',
};

async function expectAccessible(page: Page): Promise<void> {
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
}

test('báo sự cố, mất sóng thì bấm Lưu lại vẫn một mã', async ({ page }) => {
  await mockSession(page);
  await page.route(`${API}/plots`, (route) =>
    route.fulfill({ json: [{ id: 'plot-3', hillName: 'Đồi 3' }] }),
  );
  const sent: Record<string, unknown>[] = [];
  await page.route(API, (route) => {
    sent.push(route.request().postDataJSON() as Record<string, unknown>);
    return sent.length === 1 ? route.abort() : route.fulfill({ status: 201 });
  });
  await page.goto('/incidents/reports/get-list');
  await expect(page.getByText('Không có sự cố nào đang chờ')).toBeVisible();
  await page.getByRole('link', { name: 'Báo sự cố' }).click();

  // Chưa ghi chuyện gì thì chưa gửi
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page.getByText('Không được để trống')).toBeVisible();
  await page.getByLabel('Chuyện gì xảy ra').fill('Ống nước bị vỡ');
  await page.getByLabel('Ở đồi nào').selectOption('plot-3');
  await expectAccessible(page);
  await page.getByRole('button', { name: 'Lưu' }).click();
  await expect(page.getByRole('alert')).toContainText('Không kết nối được máy chủ');
  await page.getByRole('button', { name: 'Lưu' }).click();

  await expect(page).toHaveURL('/incidents/reports/get-list');
  expect(sent[1]).toMatchObject({ description: 'Ống nước bị vỡ', plotId: 'plot-3', photo: null });
  expect(sent[1]['requestId']).toBe(sent[0]['requestId']);
});

test('ghi đã xử lý kèm cách sửa, xem lại ở thẻ Đã xử lý', async ({ page }) => {
  await mockSession(page);
  let item = BROKEN_PIPE;
  await page.route(`${API}?*`, (route) => {
    const wantsResolved = route.request().url().includes('isResolved=true');
    const items = wantsResolved === (item.resolvedAt !== null) ? [item] : [];
    return route.fulfill({ json: { items, hasMore: false } });
  });
  await page.route(`${API}/incident-1/resolution`, (route) => {
    const { note } = route.request().postDataJSON() as { note: string };
    item = {
      ...item,
      resolvedAt: '2026-12-28T03:00:00Z',
      resolvedByName: 'Quản trị',
      resolutionNote: note,
    };
    return route.fulfill({ status: 204 });
  });
  await page.goto('/incidents/reports/get-list');
  await expect(page.getByText('08:15 28/12/2026')).toBeVisible();

  await page.getByRole('button', { name: 'Đã xử lý' }).last().click();
  await page.getByLabel('Đã sửa thế nào').fill('Thay ống mới');
  await expectAccessible(page);
  await page.getByRole('button', { name: 'Lưu, đã xử lý' }).click();
  await expect(page.getByText('Không có sự cố nào đang chờ')).toBeVisible();

  await page.getByRole('button', { name: 'Đã xử lý' }).click();
  await expect(page.getByText('Thay ống mới')).toBeVisible();
  await expect(page.getByText('Đã xử lý: Quản trị, 28/12/2026')).toBeVisible();
  await expectAccessible(page);
});

test('xóa phải hỏi lại, không có quyền thì không thấy nút', async ({ page }) => {
  await mockSession(page);
  await page.route(`${API}?*`, (route) =>
    route.fulfill({ json: { items: [BROKEN_PIPE], hasMore: false } }),
  );
  let deleted = 0;
  await page.route(`${API}/incident-1`, (route) => {
    deleted += 1;
    return route.fulfill({ status: 204 });
  });
  await page.goto('/incidents/reports/get-list');
  await page.getByRole('button', { name: 'Xóa' }).click();
  await expect(page.getByText('Xóa hẳn sự cố này?')).toBeVisible();
  expect(deleted).toBe(0);
  await page.getByRole('button', { name: 'Xóa', exact: true }).click();
  await expect.poll(() => deleted).toBe(1);

  const view = { view: true, create: false, update: false, delete: false };
  await mockSession(page, {
    ...ADMIN,
    permissions: { ...ADMIN.permissions, 'incidents.reports': view },
  });
  await page.route(`${API}?*`, (route) =>
    route.fulfill({ json: { items: [BROKEN_PIPE], hasMore: false } }),
  );
  await page.reload();
  await expect(page.getByText(BROKEN_PIPE.description)).toBeVisible();
  await expect(page.getByRole('link', { name: 'Báo sự cố' })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Xóa' })).toHaveCount(0);
});
