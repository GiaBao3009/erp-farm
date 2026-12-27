import { Page } from '@playwright/test';

const ALL = { view: true, create: true, update: true, delete: true };

export const ADMIN = {
  id: 'admin',
  phone: '0900000000',
  fullName: 'Quản trị',
  mustChangePassword: false,
  permissions: {
    'overview.dashboard': ALL,
    'farm.plots': ALL,
    'weather.forecast': ALL,
    'labor.attendance': ALL,
    'labor.work-orders': ALL,
    'finance.expenses': ALL,
    'settings.users': ALL,
    'settings.permission-groups': ALL,
  },
};

// Giả lập người đã đăng nhập, không cần chạy BE.
export async function mockSession(page: Page, user: object = ADMIN): Promise<void> {
  await page.route('**/api/auth/me', (route) => route.fulfill({ json: user }));
  await page.route('**/api/health', (route) => route.fulfill({ json: { status: 'ok' } }));
  // Danh sách rỗng mặc định, test nào cần dữ liệu thì khai báo lại sau hàm này
  await page.route('**/api/farm/plots', (route) => route.fulfill({ json: [] }));
  await page.route('**/api/labor/attendance?*', (route) => route.fulfill({ json: [] }));
  await page.route('**/api/labor/work-orders?*', (route) =>
    route.fulfill({ json: { items: [], hasMore: false } }),
  );
}

// Không tràn ngang trên màn hình đang mở.
export function horizontalOverflow(page: Page): Promise<number> {
  return page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
}
