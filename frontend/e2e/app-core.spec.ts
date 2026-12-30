import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

import { ADMIN, horizontalOverflow, mockSession } from './session';

const SCREENS = [
  { path: '/overview/dashboard/main', link: 'Tổng quan', heading: 'Tổng quan' },
  { path: '/farm/plots/get-list', link: 'Đồi canh tác', heading: 'Đồi canh tác' },
  { path: '/warehouse/stock/get-list', link: 'Kho', heading: 'Kho' },
  { path: '/labor/attendance/get-list', link: 'Chấm công', heading: 'Chấm công' },
  { path: '/finance/expenses/get-list', link: 'Chi phí', heading: 'Chi phí' },
  { path: '/incidents/reports/get-list', link: 'Sự cố', heading: 'Sự cố' },
  { path: '/farm/guides/get-list', link: 'AI Cẩm nang', heading: 'Cẩm nang' },
  { path: '/settings/menu/main', link: 'Cài đặt', heading: 'Cài đặt' },
];

// Điện thoại: các mục không có nút dưới đáy, phải vào từ trang Thêm
const IN_MORE = ['Kho', 'Chi phí', 'Sự cố', 'AI Cẩm nang', 'Cài đặt'];

test.beforeEach(({ page }) => mockSession(page));

for (const screen of SCREENS) {
  test(`mở "${screen.link}" từ menu`, async ({ page, isMobile }) => {
    const consoleErrors: string[] = [];
    page.on('console', (message) => {
      if (message.type() === 'error') consoleErrors.push(message.text());
    });
    await page.goto('/');

    // Bấm menu thì sang đúng màn hình. Điện thoại: tên Đồi ngắn hơn, mục ít dùng nằm trong Thêm
    const menu = page.getByRole('banner');
    const isInMore = isMobile && IN_MORE.includes(screen.link);
    const name = isInMore ? 'Thêm' : isMobile ? screen.link.replace(' canh tác', '') : screen.link;
    const link = menu.getByRole('link', { name, exact: true });
    await link.click();
    if (isInMore) {
      await page
        .getByRole('main')
        .getByRole('link', { name: new RegExp(`^${screen.link}`) })
        .click();
    }
    await expect(page).toHaveURL(screen.path);
    await expect(page.getByRole('heading', { level: 1, name: screen.heading })).toBeVisible();
    await expect(link).toHaveAttribute('aria-current', 'page');

    // Nút đủ to để bấm ngoài vườn
    const box = await link.boundingBox();
    expect(box?.height).toBeGreaterThanOrEqual(48);
    expect(box?.width).toBeGreaterThanOrEqual(48);

    // Không tràn ngang, không lỗi console, đạt chuẩn tương phản và trợ năng
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow).toBe(0);
    expect(consoleErrors).toEqual([]);
    expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  });
}

test('Cẩm nang, Sâu bệnh, Thư viện là ba thẻ của menu AI Cẩm nang, mở nhanh từ thẻ đồi', async ({
  page,
}) => {
  await page.goto('/pests');
  const tabs = page.getByRole('navigation', { name: 'Màn hình trong mục này' });
  await expect(tabs.getByRole('link')).toHaveText([/Cẩm nang/, /Sâu bệnh/, /Thư viện/]);
  await expect(page).toHaveURL('/farm/guides/get-list');
  await tabs.getByRole('link', { name: 'Sâu bệnh' }).click();
  await expect(page).toHaveURL('/pests/diagnoses/get-list');

  const plot = { id: 'plot-1', name: 'Lô 1', isActive: true };
  const hill = { id: 'hill-1', name: 'Đồi 1', areaHa: null, plots: [plot], missingTotal: 0 };
  await page.route('**/api/farm/plots', (route) => route.fulfill({ json: [hill] }));
  await page.goto('/farm/plots/get-list');
  await expect(tabs.getByRole('link')).toHaveText([/Đồi canh tác|Các đồi/, /Nhật ký/]);
  await page.getByRole('link', { name: 'Cẩm nang Đồi 1' }).click();
  await expect(page).toHaveURL('/farm/guides/get-list?hillId=hill-1');
});

test('đường dẫn không tồn tại thì về Tổng quan', async ({ page }) => {
  await page.goto('/khong-co-trang-nay');

  await expect(page).toHaveURL('/overview/dashboard/main');
});

test('chữ trong menu không đè nhau trên điện thoại hẹp 360px', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 740 });
  await page.goto('/');

  const links = page.getByRole('navigation', { name: 'Menu chính' }).getByRole('link');
  await expect(links).toHaveText([/Tổng quan/, /Đồi/, /Chấm công/, /Thêm/]);
  for (const link of await links.all()) {
    const fits = await link.evaluate((element) => element.scrollWidth <= element.clientWidth);
    expect(fits, await link.innerText()).toBe(true);
    expect((await link.boundingBox())?.width).toBeGreaterThanOrEqual(48);
  }
});

// Mỗi màn hình phải vừa khít ở mọi cỡ, kể cả máy tính bảng và màn hình rất rộng
test('mọi màn hình không tràn ngang từ 360px tới 1920px', async ({ page }) => {
  const paths = [
    ...SCREENS.map(({ path }) => path),
    '/weather/forecast/main',
    '/settings/more/main',
    '/incidents/reports/process',
    '/ai/assistant/main',
    '/settings/ai-models/main',
    '/finance/expenses/process',
    '/finance/labor-costs/get-list',
    '/finance/supply-costs/get-list',
    '/capital/overview/get-list',
    '/capital/ledger/get-list',
    '/capital/ledger/process',
    '/capital/ledger/import',
    '/capital/payables/get-list',
    '/capital/payables/process',
    '/farm/plots/process',
    '/farm/farm-logs/get-list',
    '/farm/farm-logs/process',
    '/farm/guides/get-list',
    '/pests/library/get-list',
    '/pests/library/view/thoi-re',
    '/farm/guides/process',
    '/warehouse/stock/supply',
    '/warehouse/stock/receive',
    '/warehouse/stock/issue',
    '/warehouse/stock/history',
    '/labor/attendance/process',
    '/labor/attendance/workers',
    '/labor/work-orders/get-list',
    '/labor/staff/get-list',
    '/labor/staff/process',
    '/labor/salaries/get-list',
    '/settings/users/get-list',
    '/settings/users/process',
    '/settings/permission-groups/get-list',
    '/settings/permission-groups/process',
    '/change-password',
  ];
  for (const path of paths) {
    await page.goto(path);
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    for (const width of [360, 600, 768, 820, 1024, 1280, 1920]) {
      await page.setViewportSize({ width, height: 900 });
      expect(await horizontalOverflow(page), `${path} ở ${width}px`).toBe(0);
    }
  }
});

test('trang Thêm chỉ hiện mục được xem, Cài đặt thì ai cũng thấy', async ({ page }) => {
  await page.goto('/settings/more/main');
  const items = page.getByRole('main').getByRole('link');
  await expect(items).toHaveText([
    /Kho/,
    /Chi phí/,
    /Tài chính/,
    /Sự cố/,
    /AI Cẩm nang/,
    /Thời tiết/,
    /Cài đặt/,
  ]);
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);

  // Tổ trưởng chỉ có Chấm công
  const permissions = { 'labor.attendance': ADMIN.permissions['labor.attendance'] };
  await mockSession(page, { ...ADMIN, permissions });
  await page.reload();
  await expect(items).toHaveText([/Cài đặt/]);
});
