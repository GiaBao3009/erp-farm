import AxeBuilder from '@axe-core/playwright';
import { expect, Page, test } from '@playwright/test';

import { ADMIN, horizontalOverflow, mockSession } from './session';

// Ảnh PNG 1 x 1 điểm
const PNG = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==',
  'base64',
);
const FILE = { name: 'la.png', mimeType: 'image/png', buffer: PNG };
const SAVED = {
  id: 'photo-1',
  plotName: 'Lô 1',
  hillName: 'Đồi 1',
  note: 'Lá vàng từ mép',
  thumbnail: '',
  createdByName: 'Quản trị',
  createdAt: '2026-12-28T01:15:00Z',
};

async function openScreen(page: Page, items: object[] = []): Promise<void> {
  await page.route('**/api/pests/diagnoses?*', (route) =>
    route.fulfill({ json: { items, hasMore: false } }),
  );
  await page.route('**/api/pests/diagnoses/plots', (route) =>
    route.fulfill({ json: [{ id: 'plot-1', name: 'Lô 1', hillName: 'Đồi 1' }] }),
  );
  await page.goto('/pests/diagnoses/get-list');
}

async function expectAccessible(page: Page): Promise<void> {
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
}

test('chụp ảnh rồi lưu, mất sóng thì bấm Lưu lại vẫn một mã', async ({ page }) => {
  await mockSession(page);
  await openScreen(page);
  const sent: Record<string, string>[] = [];
  await page.route('**/api/pests/diagnoses', (route) => {
    sent.push(route.request().postDataJSON());
    return sent.length === 1 ? route.abort() : route.fulfill({ status: 201 });
  });

  await expect(page.getByText('Chưa có ảnh nào')).toBeVisible();
  await page.getByLabel('Chụp ở đồi nào').selectOption({ label: 'Đồi 1, Lô 1' });
  await page.getByLabel('Chụp / chọn ảnh').setInputFiles(FILE);
  await expect(page.getByRole('img', { name: 'Ảnh vừa chọn' })).toBeVisible();
  await page.getByLabel('Dấu hiệu nhìn thấy').fill('Đốm nâu');
  await expectAccessible(page);

  await page.getByRole('button', { name: 'Lưu ảnh' }).click();
  await expect(page.getByRole('alert')).toContainText('Không kết nối được máy chủ');
  await page.getByRole('button', { name: 'Lưu ảnh' }).click();
  await expect(page.getByRole('img', { name: 'Ảnh vừa chọn' })).toBeHidden();

  expect(sent).toHaveLength(2);
  expect(sent[1]['requestId']).toBe(sent[0]['requestId']);
  expect(sent[1]).toMatchObject({ plotId: 'plot-1', note: 'Đốm nâu' });
  // Gửi đi là JPEG, kể cả khi chọn ảnh PNG
  expect(sent[1]['photo']).toMatch(/^\/9j\//);
  expect(sent[1]['thumbnail']).toMatch(/^\/9j\//);
});

test('chọn file không phải ảnh thì báo, không hiện nút lưu', async ({ page }) => {
  await mockSession(page);
  await openScreen(page);

  await page
    .getByLabel('Chụp / chọn ảnh')
    .setInputFiles({ name: 'a.txt', mimeType: 'text/plain', buffer: Buffer.from('chữ') });

  await expect(page.getByRole('alert')).toContainText('Không đọc được ảnh này');
  await expect(page.getByRole('button', { name: 'Lưu ảnh' })).toBeHidden();
});

test('xem lại ảnh lớn, lọc theo thời gian, xóa có hỏi lại', async ({ page }) => {
  await mockSession(page);
  await openScreen(page, [SAVED]);
  let deleted = 0;
  await page.route('**/api/pests/diagnoses/photo-1/photo', (route) =>
    route.fulfill({ contentType: 'image/png', body: PNG }),
  );
  await page.route('**/api/pests/diagnoses/photo-1', (route) => {
    deleted += 1;
    return route.fulfill({ status: 204 });
  });

  const item = page.getByRole('button', { name: /Lá vàng từ mép/ });
  await expect(item).toContainText('Đồi 1, Lô 1');
  await expect(item).toContainText('08:15 28/12/2026');
  await item.click();
  await expect(page.getByRole('img', { name: 'Ảnh chụp chỗ nghi bị sâu bệnh' })).toBeVisible();
  await expectAccessible(page);

  const request = page.waitForRequest(/diagnoses\?.*days=90/);
  await page.getByLabel('Thời gian').selectOption('90 ngày');
  await request;

  await page.getByRole('button', { name: 'Xóa ảnh' }).click();
  expect(deleted).toBe(0);
  await page.getByRole('button', { name: 'Xóa', exact: true }).click();
  await expect.poll(() => deleted).toBe(1);
});

test('chỉ được xem thì không có khối chụp ảnh và nút xóa', async ({ page }) => {
  const view = { view: true, create: false, update: false, delete: false };
  await mockSession(page, { ...ADMIN, permissions: { 'pests.diagnoses': view } });
  await openScreen(page, [SAVED]);

  await page.getByRole('button', { name: /Lá vàng từ mép/ }).click();
  await expect(page.getByText('Người chụp: Quản trị')).toBeVisible();
  await expect(page.getByLabel('Chụp / chọn ảnh')).toBeHidden();
  await expect(page.getByRole('button', { name: 'Xóa ảnh' })).toBeHidden();
});
