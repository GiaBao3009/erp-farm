import AxeBuilder from '@axe-core/playwright';
import { expect, Page, test } from '@playwright/test';

import { horizontalOverflow, mockSession } from './session';

test.beforeEach(({ page }) => mockSession(page));

async function expectAccessible(page: Page): Promise<void> {
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
}

test('lọc theo rễ, mở Thối rễ xem ảnh, dấu hiệu, cách chữa', async ({ page }) => {
  await page.goto('/pests/library');
  await expect(page).toHaveURL('/pests/library/get-list');
  const entries = page.getByRole('main').getByRole('listitem');
  await expect(entries).toHaveCount(17);
  await expectAccessible(page);

  // Lọc theo chỗ bị bệnh
  const filter = page.getByRole('navigation', { name: 'Lọc theo chỗ bị bệnh' });
  await filter.getByRole('link', { name: 'Rễ' }).click();
  await expect(entries).toHaveCount(2);
  await expect(filter.getByRole('link', { name: 'Rễ' })).toHaveAttribute('aria-current', 'true');

  // Xem một bệnh: mọi ảnh tải được, có tên tác giả
  await page.getByRole('link', { name: /Thối rễ/ }).click();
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
  await expect(page.getByText('FRAC P07')).toBeVisible();
  await expectAccessible(page);

  // Quay lại thì còn bộ lọc
  await page.goBack();
  await expect(entries).toHaveCount(2);
});

test('mục chưa có ảnh, chưa có cách chữa thì ghi rõ', async ({ page }) => {
  await page.goto('/pests/library/view/ray-nhay');
  await expect(page.getByText('Chưa có ảnh được phép dùng lại')).toBeVisible();
  await page.goto('/pests/library/view/bo-tri');
  await expect(page.getByText('Hỏi kỹ sư trước khi phun.')).toBeVisible();
  await expect(page.getByText('Nếu phải dùng thuốc')).toHaveCount(0);
  await page.goto('/pests/library/view/khong-co');
  await expect(page.getByText('Không có mục này')).toBeVisible();
});
