import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

import { mockSession, NO_OVERVIEW } from './session';

test('mất kết nối máy chủ thì báo lỗi, bấm kiểm tra lại thì kết nối được', async ({ page }) => {
  await mockSession(page, NO_OVERVIEW);
  let serverUp = false;
  await page.route('**/api/health', (route) =>
    serverUp ? route.fulfill({ json: { status: 'ok' } }) : route.abort(),
  );
  await page.goto('/settings/menu/main');

  // Máy chủ tắt
  const status = page.getByRole('status');
  await expect(status).toContainText('Không kết nối được máy chủ');
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);

  // Máy chủ bật lại
  serverUp = true;
  const retry = page.getByRole('button', { name: 'Kiểm tra lại' });
  // Điện thoại bấm bằng tay nên nút từ 48px, máy tính dùng chuột thì 40px
  const isPhone = (page.viewportSize()?.width ?? 0) < 768;
  expect((await retry.boundingBox())?.height).toBeGreaterThanOrEqual(isPhone ? 48 : 40);
  await retry.click();
  await expect(status).toContainText('Đã kết nối máy chủ');
});
