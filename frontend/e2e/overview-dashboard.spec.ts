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
  startedOn: '2026-12-15',
};
const TODAY = [
  WORK,
  { ...WORK, id: 'work-2', workerName: 'An', startedOn: null },
  {
    ...WORK,
    id: 'work-3',
    workerName: 'Bình',
    taskName: 'Tưới nước',
    plotId: 'plot-2',
    hillName: 'Đồi 2',
    endDate: '2026-12-27',
    isLate: false,
    startedOn: null,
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
      json: {
        ...EMPTY_DASHBOARD,
        location: { latitude: 10.5, longitude: 106.25 },
        labor: { ...EMPTY_DASHBOARD.labor, today: TODAY },
      },
    }),
  );
  await page.route('**/api/weather/forecast', (route) => route.fulfill({ json: FORECAST }));
  await page.goto(SCREEN);
}

test('bấm một đồi trên bản đồ thì chỉ xem người và việc của đồi đó', async ({ page }) => {
  await openDashboard(page);
  const jobs = page.locator('app-dashboard-job-list');
  const people = page.locator('app-dashboard-people-donut');

  // Thêm người thì vào Chấm công, Tổng quan không có nút này
  await expect(page.getByRole('link', { name: 'Thêm người' })).toHaveCount(0);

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

test('bản đồ: ảnh vệ tinh khi có khóa, đổi sang hình vẽ, ảnh lỗi thì tự về hình vẽ', async ({
  page,
}) => {
  await openDashboard(page);
  const map = page.locator('app-dashboard-farm-map');
  const drawing = map.locator('.pond');
  // Chưa có khóa thì chỉ có hình vẽ
  await expect(drawing).toHaveCount(1);

  let isBroken = false;
  await page.route('https://ibasemaps-api.arcgis.com/**', (route) =>
    isBroken
      ? route.abort()
      : route.fulfill({
          contentType: 'image/svg+xml',
          body: '<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256"><rect width="256" height="256" fill="#2f5d33"/></svg>',
        }),
  );
  await page.route('**/api/overview/dashboard', (route) =>
    route.fulfill({
      json: {
        ...EMPTY_DASHBOARD,
        location: { latitude: 10.5, longitude: 106.25 },
        imageryKey: 'khoa-gia',
      },
    }),
  );
  await page.reload();
  await expect(map.locator('image').first()).toHaveAttribute('href', /token=khoa-gia$/);
  await expect(drawing).toHaveCount(0);
  await expect(map).toContainText('Powered by Esri');
  // Vẫn bấm chọn đồi được
  await map.getByRole('button', { name: /Đồi 2/ }).click();
  await expect(map.getByRole('link', { name: 'Đồi canh tác' })).toBeVisible();

  // Đổi trong Cài đặt nhanh, tải lại trang vẫn nhớ
  await page.getByRole('button', { name: 'Cài đặt', exact: true }).click();
  const popup = page.getByRole('dialog');
  await popup.getByRole('button', { name: 'Hình vẽ' }).click();
  await page.reload();
  await expect(drawing).toHaveCount(1);
  await expect(map).not.toContainText('Powered by Esri');

  // Đổi lại trong trang Cài đặt, nhưng ảnh không tải được
  isBroken = true;
  await page.goto('/settings/menu/main');
  await page.getByRole('button', { name: 'Ảnh vệ tinh' }).click();
  await page.goto(SCREEN);
  await expect(drawing).toHaveCount(1);
});

test('bấm đồi rồi mở Đồi canh tác hoặc giao việc đúng đồi đó', async ({ page }) => {
  const plot = { areaHa: null, treeCount: null, plantingYear: null, isActive: true };
  await openDashboard(page);
  await page.route('**/api/farm/plots', (route) =>
    route.fulfill({
      json: [1, 2].map((number) => ({
        id: `hill-${number}`,
        name: `Đồi ${number}`,
        areaHa: null,
        plots: [{ ...plot, id: `plot-${number}`, hillId: `hill-${number}`, name: 'Lô 1' }],
      })),
    }),
  );
  await page.route('**/api/labor/attendance/options', (route) =>
    route.fulfill({
      json: {
        workers: [],
        tasks: [],
        plots: [1, 2].map((number) => ({
          id: `plot-${number}`,
          name: 'Lô 1',
          hillId: `hill-${number}`,
          hillName: `Đồi ${number}`,
          isActive: true,
        })),
      },
    }),
  );
  const map = page.locator('app-dashboard-farm-map');

  // Chưa chọn đồi thì chưa có nút. Đất rừng thì không giao việc
  await expect(map.getByRole('link')).toHaveText([/Chỉ đường/]);
  await map.getByRole('button', { name: /Đồi 5/ }).click();
  await expect(map.getByRole('link')).toHaveText([/Chỉ đường/, /Đồi canh tác/]);

  // Mở đồi 2 trong Đồi canh tác, rồi xem mọi đồi
  await map.getByRole('button', { name: /Đồi 2/ }).click();
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
  await map.getByRole('link', { name: 'Đồi canh tác' }).click();
  await expect(page.locator('.hill h2')).toHaveText(['Đồi 2']);
  await page.getByRole('link', { name: 'Xem mọi đồi' }).click();
  await expect(page.locator('.hill h2')).toHaveText(['Đồi 1', 'Đồi 2']);

  // Giao việc thì đồi 2 đã chọn sẵn
  await page.goto(SCREEN);
  await map.getByRole('button', { name: /Đồi 2/ }).click();
  await map.getByRole('link', { name: 'Giao việc' }).click();
  await expect(page.getByRole('combobox', { name: 'Làm ở đồi nào' })).toHaveValue('plot-2');
});

test('nút chỉ đường mở Apple Maps tới vườn, chưa có tọa độ thì ẩn', async ({ page }) => {
  await openDashboard(page);
  const link = page.getByRole('link', { name: 'Chỉ đường' });
  await expect(link).toHaveAttribute(
    'href',
    'https://maps.apple.com/directions?destination=10.5%2C106.25&mode=driving',
  );
  await expect(link).toHaveAttribute('target', '_blank');

  await page.route('**/api/overview/dashboard', (route) =>
    route.fulfill({ json: EMPTY_DASHBOARD }),
  );
  await page.reload();
  await expect(page.getByRole('heading', { name: 'Bản đồ vườn' })).toBeVisible();
  await expect(link).toHaveCount(0);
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

test('điện thoại: nút chỉ đường không che nhãn đồi', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 800 });
  await openDashboard(page);
  const button = await page.getByRole('link', { name: 'Chỉ đường' }).boundingBox();
  const labels = page.locator('app-dashboard-farm-map button.label');
  await expect(labels).not.toHaveCount(0);
  for (const label of await labels.all()) {
    const box = await label.boundingBox();
    const isBelow = box!.y >= button!.y + button!.height;
    const isLeft = box!.x + box!.width <= button!.x;
    expect(isBelow || isLeft).toBe(true);
  }
});

test('bấm khối thời tiết thì mở trang Thời tiết, có nút về Tổng quan', async ({
  page,
  isMobile,
}) => {
  await openDashboard(page);
  // Bấm vào giữa khối, không cần trúng chữ. Điện thoại chỉ có một dòng thời tiết
  const block = isMobile
    ? page.locator('app-dashboard-phone-summary .weather')
    : page.locator('app-weather-card');
  await block.scrollIntoViewIfNeeded();
  const card = (await block.boundingBox())!;
  await page.mouse.click(card.x + card.width / 2, card.y + 40);
  await expect(page).toHaveURL('/weather/forecast/main');
  await expect(page.getByRole('heading', { level: 1, name: 'Thời tiết' })).toBeVisible();
  await page.getByRole('link', { name: 'Về Tổng quan' }).click();
  await expect(page).toHaveURL('/overview/dashboard/main');
});

test('điện thoại: mở app là thấy thời tiết, 3 con số và từng đồi', async ({ page, isMobile }) => {
  await openDashboard(page);
  const summary = page.locator('app-dashboard-phone-summary');
  if (!isMobile) {
    // Máy tính giữ thẻ số và khối thời tiết như cũ
    await expect(page.locator('app-stat-cards')).toBeVisible();
    await expect(summary).toBeHidden();
    return;
  }

  await expect(summary.locator('.weather')).toContainText('21°C');
  await expect(summary.locator('.weather')).toContainText('Mưa 24 giờ tới: 1,5 mm');
  await expect(summary.locator('.number')).toHaveText([
    /3\s*Người làm/,
    /1\s*Việc trễ/,
    /0\s*Sắp hết/,
  ]);
  await expect(summary.locator('.hill')).toHaveText([
    /Đồi 1\s*Cắt cỏ: Tuấn, An\s*Trễ hạn/,
    /Đồi 2\s*Tưới nước: Bình\s*Hết hạn hôm nay/,
    /Đồi 3\s*Chưa có việc/,
    /Đồi 4\s*Chưa có việc/,
    /Đồi 5\s*Chưa canh tác/,
  ]);
  // Không lặp lại thẻ số và khối thời tiết lớn
  await expect(page.locator('app-stat-cards')).toBeHidden();
  await expect(page.locator('app-weather-card')).toBeHidden();

  await summary.locator('.hill').nth(1).click();
  await expect(page).toHaveURL('/farm/plots/get-list?hillId=hill-2');
});

test('cụm nút góc trên mở pop-up thông báo, lịch sử, cài đặt', async ({ page }) => {
  await mockSession(page);
  await page.route('**/api/overview/dashboard', (route) =>
    route.fulfill({
      json: {
        ...EMPTY_DASHBOARD,
        labor: { ...EMPTY_DASHBOARD.labor, today: TODAY },
        openIncidents: [{ id: 'incident-1', description: 'Ống tưới vỡ', hillName: null }],
        quarantines: [{ hillName: 'Đồi 3', until: '2026-12-30' }],
        loansDue: [{ id: 'loan-1', party: 'Ngân hàng A', left: '4000000.00', daysLeft: 20 }],
        payablesDue: [{ id: 'payable-1', party: 'Đại lý D', left: '900000.00', daysLeft: -3 }],
        lowSupplies: [
          { id: 's1', name: 'Lân đỏ', unit: 'kg', quantity: '1.500', minQuantity: '10.000' },
        ],
      },
    }),
  );
  await page.route('**/api/overview/dashboard/history', (route) =>
    route.fulfill({
      json: {
        date: '2026-12-27',
        recent: [
          { kind: 'watering', hillName: 'Đồi 1', doneOn: '2026-12-27', count30Days: 8 },
          { kind: 'spraying', hillName: 'Đồi 3', doneOn: '2026-12-22', count30Days: 2 },
        ],
        timeline: [
          { id: 'l1', kind: 'watering', hillName: 'Đồi 1', doneOn: '2026-12-27', note: '' },
          {
            id: 'l2',
            kind: 'spraying',
            hillName: 'Đồi 3',
            doneOn: '2026-12-22',
            note: 'Phun rầy',
          },
        ],
      },
    }),
  );
  await page.goto(SCREEN);

  // Thông báo: việc trễ đứng đầu, bấm vào thì sang đúng menu
  const top = page.getByRole('navigation', { name: 'Thông báo, lịch sử, cài đặt' }).first();
  await expect(top.getByRole('button', { name: 'Thông báo' })).toContainText('7');
  await top.getByRole('button', { name: 'Thông báo' }).click();
  const popup = page.getByRole('dialog', { name: 'Thông báo' });
  await expect(popup.getByRole('listitem')).toHaveText([
    /Cắt cỏ, Đồi 1.*Trễ 2 ngày/,
    /Hẹn trả tiền: Đại lý D.*Quá hạn 3 ngày.*900\.000/,
    /Ống tưới vỡ.*Cả vườn/,
    /Tưới nước, Đồi 2.*Hết hạn hôm nay/,
    /Đáo hạn vay: Ngân hàng A.*Còn 20 ngày.*4\.000\.000/,
    /Đồi 3: Đang cách ly thuốc.*30\/12/,
    /Lân đỏ.*còn 1,5 kg/,
  ]);
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);

  // Lịch sử: việc gần nhất theo loại, rồi dòng thời gian theo ngày
  await popup.getByRole('button', { name: 'Lịch sử' }).click();
  const history = page.getByRole('dialog', { name: 'Lịch sử' });
  await expect(history.getByRole('listitem')).toHaveText([
    /Tưới.*Đồi 1 · 8 lần\/30 ngày.*Hôm nay/,
    /Phun thuốc.*Đồi 3 · 2 lần\/30 ngày.*5 ngày trước/,
  ]);
  await history.getByRole('button', { name: 'Dòng thời gian' }).click();
  await expect(history.getByRole('heading', { level: 3 })).toHaveText([
    'CN 27/12 · Hôm nay',
    'T3 22/12 · 5 ngày trước',
  ]);
  await expect(history).toContainText('Phun rầy');
  expect(await horizontalOverflow(page)).toBe(0);
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);

  // Cài đặt, rồi đóng và mở lại
  await history.getByRole('button', { name: 'Cài đặt' }).click();
  const settings = page.getByRole('dialog', { name: 'Cài đặt' });
  await expect(settings.getByRole('button', { name: 'Đăng xuất' })).toBeVisible();
  // Bản chạy thử không gửi tin được nên chỉ có lời nhắc, không có công tắc
  await expect(settings).toContainText('App cần chạy bằng địa chỉ https');
  await expect(settings.getByRole('switch')).toHaveCount(0);
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  await settings.getByRole('button', { name: 'Đóng' }).click();
  await expect(settings).toBeHidden();
  await top.getByRole('button', { name: 'Cài đặt' }).click();
  await settings.getByRole('link', { name: 'Tất cả cài đặt' }).click();
  await expect(page).toHaveURL('/settings/menu/main');
});
