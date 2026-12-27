import AxeBuilder from '@axe-core/playwright';
import { expect, Page, test } from '@playwright/test';

import { EMPTY_DASHBOARD, horizontalOverflow, mockSession } from './session';

const SCREEN = '/overview/dashboard/main';
const WORK = {
  id: 'work-1',
  workerName: 'Tuấn',
  taskName: 'Cắt cỏ',
  plotId: 'plot-1',
  plotName: 'Lô 1',
  hillName: 'Đồi 1',
  startDate: '2026-12-20',
  endDate: '2026-12-25',
  status: 'in_progress',
  isLate: true,
  note: '',
  entries: [{ checkOutAt: null }],
};
const TODAY = [
  WORK,
  { ...WORK, id: 'work-2', workerName: 'An', entries: [] },
  {
    ...WORK,
    id: 'work-3',
    workerName: 'Bình',
    taskName: 'Tưới nước',
    plotId: 'plot-2',
    hillName: 'Đồi 2',
    endDate: '2026-12-27',
    isLate: false,
    entries: [],
  },
];
const FORECAST = {
  updatedAt: '2026-12-27T01:15:00Z',
  now: {
    temperature: 21.4,
    humidity: 69.2,
    windSpeed: 21.6,
    symbol: 'partlycloudy_day',
    rainNext24h: 1.5,
  },
  days: [{ date: '2026-12-28', minTemperature: 19.2, maxTemperature: 31.7, rain: 0 }],
};

async function openDashboard(page: Page): Promise<void> {
  await mockSession(page);
  await page.route('**/api/overview/dashboard', (route) =>
    route.fulfill({
      json: { ...EMPTY_DASHBOARD, labor: { ...EMPTY_DASHBOARD.labor, today: TODAY } },
    }),
  );
  await page.route('**/api/weather/forecast', (route) => route.fulfill({ json: FORECAST }));
  await page.goto(SCREEN);
}

test('bấm một đồi trên bản đồ thì chỉ xem người và việc của đồi đó', async ({ page }) => {
  await openDashboard(page);
  const jobs = page.locator('app-dashboard-job-list');
  const people = page.locator('app-dashboard-people-donut');

  // Cả vườn: hai người cùng việc gom thành một dòng
  await expect(jobs.locator('.job')).toHaveCount(2);
  await expect(jobs).toContainText('Trễ 2 ngày');
  await expect(jobs).toContainText('2 người: Tuấn, An');
  await expect(people.locator('.total')).toContainText('3');

  // Chỉ xem đồi 2
  const hill = page.getByRole('button', { name: /Đồi 2/ });
  await hill.click();
  await expect(hill).toHaveAttribute('aria-pressed', 'true');
  await expect(jobs.locator('.job')).toHaveText([/Tưới nước/]);
  await expect(people.locator('.total')).toContainText('1');

  // Đồi 5 chưa canh tác nên không có việc
  await page.getByRole('button', { name: /Đồi 5/ }).click();
  await expect(jobs).toContainText('Không có việc nào');

  // Quay lại cả vườn, lọc việc trễ
  await page.getByRole('button', { name: 'Xem cả vườn' }).click();
  await jobs.getByRole('button', { name: /Trễ hạn/ }).click();
  await expect(jobs.locator('.job')).toHaveText([/Cắt cỏ/]);
});

test('hiện thời tiết tại vườn, kèm nguồn', async ({ page }) => {
  await openDashboard(page);
  const weather = page.locator('app-weather-card');

  await expect(weather).toContainText('21°C');
  await expect(weather).toContainText('1,5 mm');
  await expect(weather).toContainText('T2 28/12');
  await expect(weather).toContainText('MET Norway, cập nhật 08:15 27/12');
});

test('không lấy được thời tiết thì phần còn lại vẫn dùng được', async ({ page }) => {
  await openDashboard(page);
  await page.route('**/api/weather/forecast', (route) =>
    route.fulfill({
      status: 503,
      json: { code: 'UNAVAILABLE', message: 'Chưa lấy được thời tiết' },
    }),
  );
  await page.reload();

  await expect(page.getByText('Chưa lấy được thời tiết')).toBeVisible();
  await expect(page.locator('app-dashboard-job-list .job')).toHaveCount(2);
});

test('vừa mọi cỡ màn hình, đạt trợ năng, nút đủ to để chạm', async ({ page, isMobile }) => {
  await openDashboard(page);
  await expect(page.locator('app-dashboard-job-list .job')).toHaveCount(2);
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  if (isMobile) {
    for (const button of await page.locator('app-dashboard-farm-map button').all()) {
      expect((await button.boundingBox())?.height).toBeGreaterThanOrEqual(44);
    }
  }
  for (const width of [360, 768, 1024, 1152, 1280, 1920]) {
    await page.setViewportSize({ width, height: 900 });
    expect(await horizontalOverflow(page), `${width}px`).toBe(0);
  }
});
