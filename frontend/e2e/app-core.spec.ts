import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

import { ADMIN, horizontalOverflow, mockSession, NO_OVERVIEW } from './session';

const SCREENS = [
  { path: '/overview/dashboard/main', link: 'Tổng quan', heading: 'Tổng quan' },
  { path: '/farm/plots/get-list', link: 'Đồi canh tác', heading: 'Đồi canh tác' },
  { path: '/warehouse/stock/get-list', link: 'Kho', heading: 'Kho' },
  { path: '/labor/attendance/get-list', link: 'Chấm công', heading: 'Chấm công' },
  { path: '/finance/expenses/get-list', link: 'Chi phí', heading: 'Chi phí' },
  { path: '/capital/overview/get-list', link: 'Tài chính', heading: 'Tài chính' },
  { path: '/farm/guides/get-list', link: 'AI Cẩm nang', heading: 'Cẩm nang' },
];

// Điện thoại: 3 nút dưới đáy, các mục khác vào từ hàng biểu tượng ở Tổng quan
const AT_BOTTOM = ['Tổng quan', 'Chấm công'];

test.beforeEach(({ page }) => mockSession(page));

for (const screen of SCREENS) {
  test(`mở "${screen.link}" từ menu`, async ({ page, isMobile }) => {
    const consoleErrors: string[] = [];
    page.on('console', (message) => {
      if (message.type() === 'error') consoleErrors.push(message.text());
    });
    await page.goto('/');

    // Bấm menu thì sang đúng màn hình. Điện thoại: vào từ Tổng quan thì nút Tổng quan vẫn sáng
    const menu = page.getByRole('navigation', { name: 'Menu chính' });
    const isAtBottom = !isMobile || AT_BOTTOM.includes(screen.link);
    const link = isAtBottom
      ? menu.getByRole('link', { name: screen.link, exact: true })
      : page
          .getByRole('navigation', { name: 'Các mục' })
          .getByRole('link', { name: screen.link.replace(' canh tác', ''), exact: true });
    const box = await link.boundingBox();
    await link.click();
    await expect(page).toHaveURL(screen.path);
    await expect(page.getByRole('heading', { level: 1, name: screen.heading })).toBeVisible();
    const active = isAtBottom ? screen.link : 'Tổng quan';
    await expect(menu.getByRole('link', { name: active, exact: true })).toHaveAttribute(
      'aria-current',
      'page',
    );

    // Nút đủ to để bấm ngoài vườn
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

test('Cẩm nang, Sâu bệnh, Thư viện là ba thẻ của menu AI Cẩm nang', async ({ page }) => {
  await page.goto('/pests');
  const tabs = page.getByRole('navigation', { name: 'Màn hình trong mục này' });
  await expect(tabs.getByRole('link')).toHaveText([/Cẩm nang/, /Sâu bệnh/, /Thư viện/]);
  await expect(page).toHaveURL('/farm/guides/get-list');
  await tabs.getByRole('link', { name: 'Sâu bệnh' }).click();
  await expect(page).toHaveURL('/pests/diagnoses/get-list');
});

test('Sự cố là thẻ của Đồi canh tác, có số việc chưa xử lý, đường dẫn cũ vẫn mở được', async ({
  page,
}) => {
  await page.route('**/api/incidents/reports/open-count', (route) =>
    route.fulfill({ json: { count: 2 } }),
  );
  await page.goto('/farm');
  const tabs = page.getByRole('navigation', { name: 'Màn hình trong mục này' });
  await expect(tabs.getByRole('link')).toHaveText([/Các đồi/, /Sự cố\s*2/, /Nhật ký/]);
  await tabs.getByRole('link', { name: /Sự cố/ }).click();
  await expect(page).toHaveURL('/incidents/reports/get-list');
  await expect(tabs.getByRole('link', { name: /Sự cố/ })).toHaveAttribute('aria-current', 'page');
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);

  await page.goto('/incidents');
  await expect(page).toHaveURL('/incidents/reports/get-list');
  await expect(tabs).toBeVisible();

  // Chỉ có quyền Sự cố thì vẫn thấy Đồi canh tác, bấm vào là tới Sự cố
  const permissions = { 'incidents.reports': ADMIN.permissions['incidents.reports'] };
  await mockSession(page, { ...ADMIN, permissions });
  await page.goto('/');
  await expect(page).toHaveURL('/incidents/reports/get-list');
  await expect(page.getByRole('heading', { level: 1, name: 'Sự cố' })).toBeVisible();
});

test('Cài đặt không nằm trong menu, ai không xem được Tổng quan mới có', async ({
  page,
  isMobile,
}) => {
  await page.goto('/farm/plots/get-list');
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  await expect(page.getByRole('link', { name: 'Cài đặt' })).toHaveCount(0);
  // Viên thuốc thông báo, lịch sử, cài đặt chỉ có ở Tổng quan
  await expect(page.getByRole('button', { name: 'Cài đặt' })).toHaveCount(0);
  // Đường dẫn cũ mở pop-up ở Tổng quan
  await page.goto('/settings/menu/main');
  await expect(page.getByRole('dialog', { name: 'Cài đặt' })).toBeVisible();
  await expect(page).toHaveURL('/overview/dashboard/main?panel=settings');
  await page.keyboard.press('Escape');
  await expect(page).toHaveURL('/overview/dashboard/main');

  await mockSession(page, NO_OVERVIEW);
  await page.goto('/farm/plots/get-list');
  if (isMobile) await page.getByRole('link', { name: 'Thêm', exact: true }).click();
  await page.getByRole('link', { name: 'Cài đặt' }).click();
  await expect(page).toHaveURL('/settings/menu/main');
  await expect(page.getByRole('button', { name: 'Đăng xuất' })).toBeVisible();
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
});

test('chọn cỡ chữ: chữ to nhỏ theo, tải lại vẫn nhớ', async ({ page }) => {
  await page.goto('/settings/menu/main');
  const root = () =>
    page.evaluate(() => parseFloat(getComputedStyle(document.documentElement).fontSize));
  const popup = page.getByRole('dialog', { name: 'Cài đặt' });
  await expect(popup.getByRole('button', { name: 'Vừa' })).toHaveAttribute('aria-pressed', 'true');
  expect(await root()).toBe(16);
  await popup.getByRole('button', { name: 'Lớn' }).click();
  expect(await root()).toBeCloseTo(18.4);
  await page.reload();
  await expect(popup.getByRole('button', { name: 'Lớn' })).toHaveAttribute('aria-pressed', 'true');
  expect(await root()).toBeCloseTo(18.4);
  await popup.getByRole('button', { name: 'Nhỏ' }).click();
  expect(await root()).toBeCloseTo(14.4);
  // Ô nhập không nhỏ hơn 16px, nếu không iPhone tự phóng to trang
  await page.goto('/farm/plots/process');
  const input = page.getByLabel('Tên đồi');
  expect(await input.evaluate((node) => parseFloat(getComputedStyle(node).fontSize))).toBe(16);
});

test('đường dẫn không tồn tại thì về Tổng quan', async ({ page }) => {
  await page.goto('/khong-co-trang-nay');

  await expect(page).toHaveURL('/overview/dashboard/main');
});

test('chữ trong menu không đè nhau trên điện thoại hẹp 360px', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 740 });
  await page.goto('/');

  const links = page.getByRole('navigation', { name: 'Menu chính' }).getByRole('link');
  await expect(links).toHaveText([/Tổng quan/, /Nói AI/, /Chấm công/]);
  // Nói AI là nút tròn to nhất, ở giữa
  const ask = (await links.nth(1).boundingBox())!;
  expect(Math.abs(ask.x + ask.width / 2 - 180)).toBeLessThanOrEqual(2);
  expect(ask.width).toBe(ask.height);
  expect(ask.height).toBeGreaterThanOrEqual(64);
  for (const link of await links.all()) {
    const fits = await link.evaluate((element) => element.scrollWidth <= element.clientWidth);
    expect(fits, await link.innerText()).toBe(true);
    expect((await link.boundingBox())?.width).toBeGreaterThanOrEqual(48);
  }
});

// Mỗi màn hình phải vừa khít ở mọi cỡ, kể cả máy tính bảng và màn hình rất rộng
const PATHS = [
  ...SCREENS.map(({ path }) => path),
  '/weather/forecast/main',
  '/overview/dashboard/main?panel=settings',
  '/incidents/reports/get-list',
  '/incidents/reports/process',
  '/ai/assistant/main',
  '/settings/ai-models/main',
  '/finance/expenses/process',
  '/finance/labor-costs/get-list',
  '/finance/supply-costs/get-list',
  '/capital/ledger/get-list',
  '/capital/ledger/process',
  '/capital/ledger/import',
  '/capital/payables/get-list',
  '/capital/payables/process',
  '/farm/plots/process',
  '/farm/farm-logs/get-list',
  '/farm/farm-logs/process',
  '/pests/library/get-list',
  '/pests/library/view/thoi-re',
  '/pests/library/prevention',
  '/pests/library/care',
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
for (const path of PATHS) {
  test(`${path} không tràn ngang từ 360px tới 1920px`, async ({ page }) => {
    await page.goto(path);
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    for (const width of [360, 600, 768, 820, 1024, 1280, 1920]) {
      await page.setViewportSize({ width, height: 900 });
      expect(await horizontalOverflow(page), `${path} ở ${width}px`).toBe(0);
    }
  });
}

test('trang Thêm dành cho người không xem được Tổng quan, chỉ hiện mục được xem', async ({
  page,
}) => {
  await page.goto('/settings/more/main');
  await expect(page).toHaveURL('/overview/dashboard/main');
  await mockSession(page, NO_OVERVIEW);
  await page.goto('/settings/more/main');
  const items = page.getByRole('main').getByRole('link');
  await expect(items).toHaveText([
    /Đồi canh tác/,
    /Kho/,
    /Chi phí/,
    /Tài chính/,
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
