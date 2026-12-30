import AxeBuilder from '@axe-core/playwright';
import { expect, Page, test } from '@playwright/test';

import { horizontalOverflow, mockSession } from './session';

const SUCCESS = {
  id: 'photo-2',
  hillName: 'Đồi 3',
  sign: 'Lá xoăn lại',
  thumbnail: '',
  createdAt: '2026-12-24T01:00:00Z',
  treatment: { outcome: 'cured', steps: ['Tỉa cành'], note: 'Tưới thêm.', group: 'FRAC P07' },
};

test.beforeEach(async ({ page }) => {
  await mockSession(page);
  await page.route('**/api/pests/diagnoses/successes', (route) =>
    route.fulfill({
      json: [
        { ...SUCCESS, disease: 'Thối rễ' },
        { ...SUCCESS, id: 'photo-3', disease: 'Xoăn lá' },
      ],
    }),
  );
});

async function expectAccessible(page: Page): Promise<void> {
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
}

test('lọc theo rễ, mở Thối rễ xem ảnh, dấu hiệu, cách chữa', async ({ page }) => {
  await page.goto('/pests/library');
  await expect(page).toHaveURL('/pests/library/get-list');
  const entries = page.getByRole('main').getByRole('listitem');
  // 23 mục trong tài liệu, thêm một bệnh chỉ vườn mình ghi
  await expect(entries).toHaveCount(24);
  await expectAccessible(page);

  // Lọc theo chỗ bị bệnh
  const filter = page.getByRole('navigation', { name: 'Lọc theo chỗ bị bệnh' });
  await filter.getByRole('link', { name: 'Rễ' }).click();
  await expect(entries).toHaveCount(3);
  await expect(filter.getByRole('link', { name: 'Rễ' })).toHaveAttribute('aria-current', 'true');

  // Xem một bệnh: mọi ảnh tải được, có tên tác giả
  await page.getByRole('link', { name: /^Thối rễ/ }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Thối rễ' })).toBeVisible();
  const photos = page.locator('figure img');
  await expect(photos).toHaveCount(4);
  for (const photo of await photos.all()) {
    await expect(photo).toHaveJSProperty('complete', true);
    expect(await photo.evaluate((image: HTMLImageElement) => image.naturalWidth)).toBeGreaterThan(
      0,
    );
  }
  await expect(page.getByRole('link', { name: /Ảnh: Xing/ })).toHaveCount(4);
  await expect(page.getByText('Xới nhẹ quanh gốc')).toBeVisible();
  await expect(page.getByText('FRAC P07', { exact: true })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Cách phòng' })).toBeVisible();
  await expect(page.getByText('Đồi 3, 24/12/2026: khỏi')).toBeVisible();
  await expect(page.getByText('Tỉa cành. Tưới thêm.')).toBeVisible();
  await expectAccessible(page);

  // Quay lại thì còn bộ lọc
  await page.goBack();
  await expect(entries).toHaveCount(3);
});

test('mục chưa có ảnh, chưa có cách chữa thì ghi rõ', async ({ page }) => {
  await page.goto('/pests/library/view/sau-duc-than');
  await expect(page.getByText('Chưa có ảnh được phép đưa vào app')).toBeVisible();
  await expect(page.getByRole('link', { name: /Xem ảnh trong Sổ tay/ })).toHaveAttribute(
    'href',
    /#page=45$/,
  );
  await page.goto('/pests/library/view/bo-tri');
  await expect(page.getByText('Hỏi kỹ sư trước khi phun.')).toBeVisible();
  await expect(page.getByText('Nếu phải dùng thuốc')).toHaveCount(0);
  await page.goto('/pests/library/view/khong-co');
  await expect(page.getByText('Không có mục này')).toBeVisible();
});

test('Vườn mình đã làm: có cả bệnh tài liệu không có', async ({ page }) => {
  await page.goto('/pests/library/get-list?part=own');
  const entries = page.getByRole('main').getByRole('listitem');
  await expect(entries).toHaveCount(2);
  await expect(entries.first()).toContainText('Đã làm được 1 lần');
  await page.getByRole('link', { name: /Xoăn lá/ }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Xoăn lá' })).toBeVisible();
  await expect(page.getByText('Tài liệu chưa có mục này.')).toBeVisible();
  await expect(page.getByText('Nhóm thuốc: FRAC P07')).toBeVisible();
  await expectAccessible(page);
});

test('Phòng bệnh, Chăm sóc mở sẵn Năm 2 và có bảng phân', async ({ page }) => {
  await page.goto('/pests/library/get-list');
  const views = page.getByRole('navigation', { name: 'Phần của Thư viện' });
  await views.getByRole('link', { name: 'Phòng bệnh' }).click();
  await expect(page.getByRole('heading', { level: 2 })).toHaveCount(8);
  await expectAccessible(page);

  await views.getByRole('link', { name: 'Chăm sóc' }).click();
  await expect(page.getByRole('heading', { name: 'Năm 2: nuôi tán và bộ rễ' })).toBeVisible();
  await expect(page.getByText('Vườn đang ở đây')).toBeVisible();
  await expect(page.getByText('Lượng phân cho một cây, cả năm')).toBeVisible();
  await expect(page.getByText('652 đến 978 g')).toBeVisible();
  await expectAccessible(page);

  await page.getByRole('link', { name: 'Có trái' }).click();
  await expect(page.getByText('Vườn đang ở đây')).toHaveCount(0);
  await expect(page.getByText('Lượng phân cho một cây, cả năm')).toHaveCount(0);
  await expectAccessible(page);
});
