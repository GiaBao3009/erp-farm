import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

import { ADMIN, mockSession } from './session';

const UNAUTHORIZED = { status: 401, json: { code: 'UNAUTHORIZED', message: 'Bạn cần đăng nhập' } };

test('chưa đăng nhập thì về trang đăng nhập, sai rồi đúng thì vào được', async ({ page }) => {
  // Màn hình mở ra sau đăng nhập cũng dùng dữ liệu giả lập
  await mockSession(page);
  await page.route('**/api/auth/me', (route) => route.fulfill(UNAUTHORIZED));
  await page.route('**/api/auth/login', (route) =>
    route.request().postDataJSON().password === 'dung-mat-khau'
      ? route.fulfill({ json: ADMIN })
      : route.fulfill({ status: 401, json: { code: 'LOGIN_FAILED', message: 'Sai mật khẩu' } }),
  );
  await page.goto('/finance/expenses/get-list');
  await expect(page).toHaveURL('/login');
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);

  // Bỏ trống
  const submit = page.getByRole('button', { name: 'Đăng nhập' });
  await submit.click();
  await expect(page.getByText('Không được để trống')).toHaveCount(2);

  // Sai mật khẩu
  await page.getByLabel('Số điện thoại').fill('0900000000');
  await page.getByLabel('Mật khẩu').fill('sai');
  await submit.click();
  await expect(page.getByText('Sai mật khẩu')).toBeVisible();

  // Đúng mật khẩu
  await page.getByLabel('Mật khẩu').fill('dung-mat-khau');
  await submit.click();
  await expect(page).toHaveURL('/overview/dashboard/main');
});

test('mật khẩu tạm thì phải đổi trước khi vào app', async ({ page }) => {
  // Màn hình mở ra sau đăng nhập cũng dùng dữ liệu giả lập
  await mockSession(page);
  let mustChangePassword = true;
  await page.route('**/api/auth/me', (route) =>
    route.fulfill({ json: { ...ADMIN, mustChangePassword } }),
  );
  await page.route('**/api/auth/change-password', (route) => {
    mustChangePassword = false;
    return route.fulfill({ status: 204 });
  });
  await page.goto('/farm/plots/get-list');
  await expect(page).toHaveURL('/change-password');
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);

  // Nhập lại không khớp
  await page.getByLabel('Mật khẩu hiện tại').fill('mat-khau-tam');
  await page.getByLabel('Mật khẩu mới (từ 8 ký tự)').fill('mat-khau-moi');
  await page.getByLabel('Nhập lại mật khẩu mới').fill('khac-han');
  await page.getByRole('button', { name: 'Lưu mật khẩu' }).click();
  await expect(page.getByText('Hai mật khẩu mới chưa giống nhau')).toBeVisible();

  // Khớp
  await page.getByLabel('Nhập lại mật khẩu mới').fill('mat-khau-moi');
  await page.getByRole('button', { name: 'Lưu mật khẩu' }).click();
  await expect(page).toHaveURL('/overview/dashboard/main');
});
