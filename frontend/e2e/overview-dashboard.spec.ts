import AxeBuilder from '@axe-core/playwright';
import { expect, Page, test } from '@playwright/test';

import { ADMIN, EMPTY_DASHBOARD, horizontalOverflow, mockSession } from './session';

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
        labor: { peopleCount: 7, today: TODAY },
      },
    }),
  );
  await page.route('**/api/weather/forecast', (route) => route.fulfill({ json: FORECAST }));
  await page.goto(SCREEN);
}

test('bấm một đồi trên bản đồ thì chỉ xem người và việc của đồi đó', async ({ page, isMobile }) => {
  await openDashboard(page);
  if (isMobile) {
    // Điện thoại: chi tiết hiện ngay dưới bản đồ, không có khối Việc riêng
    const panel = page.locator('app-dashboard-farm-map .panel');
    await expect(page.locator('app-dashboard-job-list')).toBeHidden();
    await expect(panel).toBeHidden();
    await page.getByRole('button', { name: /Đồi 1/ }).click();
    await expect(panel).toContainText(/Đồi 1.*Trễ hạn.*Cắt cỏ: Tuấn, An/s);
    await page.getByRole('button', { name: /Đồi 3/ }).click();
    await expect(panel).toContainText('Chưa có người làm.');
    return;
  }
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
  await expect(map.getByRole('link', { name: 'Mở đồi' })).toBeVisible();

  // Đổi trong Cài đặt nhanh, tải lại trang vẫn nhớ
  await page.getByRole('button', { name: 'Cài đặt', exact: true }).click();
  const popup = page.getByRole('dialog');
  await popup.getByRole('button', { name: 'Hình vẽ' }).click();
  await page.reload();
  await expect(drawing).toHaveCount(1);
  await expect(map).not.toContainText('Powered by Esri');

  // Đổi lại, nhưng ảnh không tải được
  isBroken = true;
  await page.getByRole('button', { name: 'Cài đặt', exact: true }).click();
  await page.getByRole('button', { name: 'Ảnh vệ tinh' }).click();
  await page.goto(SCREEN);
  await expect(drawing).toHaveCount(1);
});

test('bấm đồi rồi mở Đồi canh tác hoặc giao việc đúng đồi đó', async ({ page }) => {
  const plot = { areaHa: null, treeCount: null, plantingYear: null, age: null, isActive: true };
  await openDashboard(page);
  await page.route('**/api/farm/plots', (route) =>
    route.fulfill({
      json: [1, 2].map((number) => ({
        id: `hill-${number}`,
        name: `Đồi ${number}`,
        areaHa: null,
        missingTotal: 0,
        lastLog: null,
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
  await expect(map.getByRole('link')).toHaveText([/Chỉ đường/, /Mở đồi/]);

  // Mở đồi 2 trong Đồi canh tác, rồi xem mọi đồi
  await map.getByRole('button', { name: /Đồi 2/ }).click();
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
  await map.getByRole('link', { name: 'Mở đồi' }).click();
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

test('hiện thời tiết tại vườn, kèm nguồn', async ({ page, isMobile }) => {
  await openDashboard(page);
  if (isMobile) {
    // Điện thoại: một dòng trên đầu, nguồn và 9 ngày ở trang Thời tiết
    await expect(page.getByRole('link', { name: /^Thời tiết: 21°C/ })).toContainText(
      /21°C\s*Có mây · Mưa 24 giờ: 1,5 mm/,
    );
    await expect(page.locator('app-weather-card')).toBeHidden();
    return;
  }
  const weather = page.locator('app-weather-card');

  await expect(weather).toContainText('21°C');
  await expect(weather).toContainText('1,5 mm');
  await expect(weather).toContainText('T2 28/12');
  await expect(weather).toContainText('MET Norway, cập nhật 08:15 27/12');
});

test('không lấy được thời tiết thì phần còn lại vẫn dùng được', async ({ page, isMobile }) => {
  await openDashboard(page);
  await page.route('**/api/weather/forecast', (route) =>
    route.fulfill({
      status: 503,
      json: { code: 'UNAVAILABLE', message: 'Chưa lấy được thời tiết' },
    }),
  );
  await page.reload();

  if (isMobile) {
    await expect(page.locator('app-dashboard-phone-summary .number')).toHaveCount(3);
    await expect(page.locator('header .sky')).toHaveCount(0);
    return;
  }
  await expect(page.getByText('Chưa lấy được thời tiết')).toBeVisible();
  await expect(page.locator('app-dashboard-job-list .job')).toHaveCount(2);
});

test('vừa mọi cỡ màn hình, đạt trợ năng, nút đủ to để chạm', async ({ page, isMobile }) => {
  await openDashboard(page);
  await expect(page.locator('app-dashboard-farm-map button').first()).toBeVisible();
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
    ? page.getByRole('link', { name: /^Thời tiết:/ })
    : page.locator('app-weather-card');
  await block.scrollIntoViewIfNeeded();
  const card = (await block.boundingBox())!;
  await page.mouse.click(card.x + card.width / 2, card.y + 20);
  await expect(page).toHaveURL('/weather/forecast/main');
  await expect(page.getByRole('heading', { level: 1, name: 'Thời tiết' })).toBeVisible();
  await page.getByRole('link', { name: 'Về Tổng quan' }).click();
  await expect(page).toHaveURL('/overview/dashboard/main');
});

test('điện thoại: tên app, 3 con số, các mục, việc nên làm, mỗi thứ một chỗ', async ({
  page,
  isMobile,
}) => {
  await openDashboard(page);
  await page.route('**/api/overview/dashboard', (route) =>
    route.fulfill({
      json: {
        ...EMPTY_DASHBOARD,
        labor: { peopleCount: 7, today: TODAY },
        lowSupplies: [
          { id: 's1', name: 'Lân đỏ', unit: 'kg', quantity: '1.500', minQuantity: '10.000' },
        ],
        suggestions: [
          { hillId: 'hill-1', hillName: 'Đồi 1', taskName: 'Bón vôi', kind: 'fertilizing' },
        ],
      },
    }),
  );
  await page.reload();
  const summary = page.locator('app-dashboard-phone-summary');
  if (!isMobile) {
    // Máy tính giữ thẻ số và khối thời tiết như cũ. Người làm đếm mỗi người một lần
    await expect(page.locator('app-stat-cards')).toContainText(/Người làm\s*7/);
    await expect(summary).toBeHidden();
    await expect(page.locator('app-dashboard-phone-suggestions')).toBeHidden();
    return;
  }

  // Đầu trang gọn: tên app, ngày, thời tiết, không quá 120px
  const top = page.locator('header.top');
  await expect(top.getByText('Quản lý vườn')).toBeVisible();
  await expect(top.getByText('Chủ Nhật, 27/12/2026')).toBeVisible();
  expect((await top.boundingBox())?.height).toBeLessThanOrEqual(120);

  await expect(summary.locator('.number')).toHaveText([
    /7\s*Người làm/,
    /1\s*Việc trễ/,
    /1\s*Sắp hết/,
  ]);
  await expect(summary.locator('.area')).toHaveText([
    /Đồi/,
    /Kho/,
    /Chi phí/,
    /Tài chính/,
    /AI Cẩm nang/,
  ]);
  // Không lặp lại thẻ số, khối thời tiết, việc, vật tư, tiền công
  for (const block of [
    'app-stat-cards',
    'app-weather-card',
    'app-dashboard-job-list',
    'app-dashboard-people-donut',
    'app-dashboard-low-supplies',
    'app-dashboard-payroll-links',
  ]) {
    await expect(page.locator(block)).toBeHidden();
  }
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);

  // Việc trễ mở đúng phần quá hạn, Sắp hết hàng mở đúng bộ lọc trong Kho
  await summary.getByRole('link', { name: /Việc trễ/ }).click();
  await expect(page).toHaveURL('/labor/attendance/get-list?only=late');
  await expect(page.getByRole('link', { name: 'Xem mọi người' })).toBeVisible();
  await page.goBack();
  await summary.getByRole('link', { name: /Sắp hết/ }).click();
  await expect(page).toHaveURL('/warehouse/stock/get-list?only=low');
  await page.goBack();

  // Việc nên làm: bấm một dòng là mở phiếu giao việc đã điền sẵn
  await page.getByRole('link', { name: /Đồi 1\s*Bón vôi/ }).click();
  await expect(page).toHaveURL(/labor\/attendance\/process\?hillId=hill-1&taskName=/);
});

test('điện thoại: mục không được xem thì không có biểu tượng', async ({ page, isMobile }) => {
  test.skip(!isMobile, 'Hàng biểu tượng chỉ có trên điện thoại');
  const { permissions } = ADMIN;
  await mockSession(page, {
    ...ADMIN,
    permissions: {
      'overview.dashboard': permissions['overview.dashboard'],
      'warehouse.stock': permissions['warehouse.stock'],
    },
  });
  await page.goto(SCREEN);
  await expect(page.locator('app-dashboard-phone-summary .area')).toHaveText([/Kho/]);
});

test('cụm nút góc trên mở pop-up thông báo, lịch sử, cài đặt', async ({ page }) => {
  await mockSession(page);
  await page.route('**/api/overview/dashboard', (route) =>
    route.fulfill({
      json: {
        ...EMPTY_DASHBOARD,
        labor: { peopleCount: 1, today: TODAY },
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

  // Thông báo: gấp nhất đứng đầu. Việc trễ, hàng sắp hết đã có con số riêng nên không nhắc lại
  const top = page.getByRole('navigation', { name: 'Thông báo, lịch sử, cài đặt' }).first();
  await expect(top.getByRole('button', { name: 'Thông báo' })).toContainText('5');
  await top.getByRole('button', { name: 'Thông báo' }).click();
  const popup = page.getByRole('dialog', { name: 'Thông báo' });
  await expect(popup.getByRole('listitem')).toHaveText([
    /Hẹn trả tiền: Đại lý D.*Quá hạn 3 ngày.*900\.000/,
    /Ống tưới vỡ.*Cả vườn/,
    /Tưới nước, Đồi 2.*Hết hạn hôm nay/,
    /Đáo hạn vay: Ngân hàng A.*Còn 20 ngày.*4\.000\.000/,
    /Đồi 3: Đang cách ly thuốc.*30\/12/,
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
  // Mọi mục cài đặt nằm ngay trong pop-up
  await expect(settings.getByRole('link')).toHaveText([
    /Người dùng/,
    /Nhóm quyền/,
    /Model AI/,
    /Đổi mật khẩu/,
  ]);
  await settings.getByRole('link', { name: 'Người dùng' }).click();
  await expect(page).toHaveURL('/settings/users/get-list');
  await page.getByRole('link', { name: 'Về Cài đặt' }).click();
  await expect(settings).toBeVisible();
});
