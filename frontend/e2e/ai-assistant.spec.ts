import AxeBuilder from '@axe-core/playwright';
import { expect, Page, test } from '@playwright/test';

import { ADMIN, horizontalOverflow, mockSession } from './session';

const API = '**/api/ai/assistant';
// Ảnh PNG 1 x 1 điểm
const FILE = {
  name: 'hoa-don.png',
  mimeType: 'image/png',
  buffer: Buffer.from(
    'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==',
    'base64',
  ),
};
const TASK = {
  kind: 'task',
  heard: 'mai cho Tuấn phun rầy đồi 1',
  taskName: 'Phun rầy',
  taskKind: 'spraying',
  plotId: 'plot-1',
  startDate: '2026-12-29',
  endDate: null,
  workerNames: ['Tuấn'],
  note: '',
  supplies: [{ supplyId: 'supply-1', quantity: null }],
};
const BILL = {
  kind: 'bill',
  heard: '',
  boughtOn: '2026-12-27',
  total: '1900000',
  items: [
    {
      name: 'NPK 16-16-8',
      category: 'fertilizer',
      supplyId: 'npk',
      quantity: '2',
      unit: 'bao',
      unitPrice: '800000',
      amount: '1600000',
    },
    {
      name: 'Dây thừng',
      category: 'other',
      supplyId: null,
      quantity: '1',
      unit: 'cuộn',
      unitPrice: '200000',
      amount: '200000',
    },
  ],
};

async function mockAssistant(page: Page, answer: object): Promise<Record<string, string>[]> {
  const asked: Record<string, string>[] = [];
  await page.route(`${API}/options`, (route) =>
    route.fulfill({
      json: { isEnabled: true, supplies: [{ id: 'npk', name: 'Phân NPK 16-16-8', unit: 'bao' }] },
    }),
  );
  await page.route(`${API}/drafts`, (route) => {
    asked.push(route.request().postDataJSON() as Record<string, string>);
    return route.fulfill({ json: answer });
  });
  return asked;
}

async function expectAccessible(page: Page): Promise<void> {
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
}

test('nói để giao việc: gửi đoạn ghi âm WAV, mở form đã điền sẵn, chưa lưu gì', async ({
  page,
}) => {
  await mockSession(page);
  const asked = await mockAssistant(page, TASK);
  await page.route('**/api/labor/attendance/options', (route) =>
    route.fulfill({
      json: {
        workers: [{ id: 'worker-1', name: 'Tuấn', currentTask: null }],
        plots: [{ id: 'plot-1', name: 'Lô 1', hillName: 'Đồi 1', isActive: true }],
        tasks: [],
        supplies: [
          {
            id: 'supply-1',
            name: 'Thuốc A',
            category: 'pesticide',
            unit: 'chai',
            quantity: '5.000',
            quarantineDays: null,
            moaGroups: [],
            photoAt: null,
          },
        ],
        lastSprays: [],
      },
    }),
  );
  // Micro giả phát một tiếng bíp
  await page.addInitScript(() => {
    navigator.mediaDevices.getUserMedia = () => {
      const context = new AudioContext();
      const target = context.createMediaStreamDestination();
      const beep = context.createOscillator();
      beep.connect(target);
      beep.start();
      return Promise.resolve(target.stream);
    };
  });
  await page.goto('/overview/dashboard/main');
  await page.getByRole('link', { name: 'Nói AI' }).click();
  await expectAccessible(page);

  await page.getByRole('button', { name: 'Bấm để nói' }).click();
  await expect(page.getByText('Đang nghe')).toBeVisible();
  // Nói dưới nửa giây thì trình duyệt chưa kịp ghi tiếng nào, file rỗng
  await page.waitForTimeout(1500);
  await page.getByRole('button', { name: 'Nói xong' }).click();

  await expect(page).toHaveURL('/labor/attendance/process');
  await expect(page.getByText('AI đã điền sẵn, chưa lưu')).toContainText(TASK.heard);
  await expect(page.getByLabel('Làm việc gì')).toHaveValue('Phun rầy');
  await expect(page.getByText('Đã chọn (1)')).toBeVisible();
  await expect(page.getByLabel('Từ ngày')).toHaveValue('2026-12-29');
  await expect(page.getByLabel('Đến ngày')).toHaveValue('2026-12-29');
  // AI không nghe lượng thì để trống cho người dùng điền
  await expect(page.getByLabel('Số lượng')).toHaveValue('');
  // Đầu file là "RIFF"
  expect(asked[0]['audio']).toMatch(/^UklGR/);
});

test('gõ để báo sự cố: mở form sự cố đã điền sẵn', async ({ page }) => {
  await mockSession(page);
  const asked = await mockAssistant(page, {
    kind: 'incident',
    heard: 'ống đồi 1 vỡ',
    description: 'Ống nước bị vỡ',
    plotId: null,
  });
  await page.goto('/ai/assistant/main');
  await page.getByLabel('Hoặc gõ vào đây').fill('ống đồi 1 vỡ');
  await page.getByRole('button', { name: 'Gửi AI' }).click();

  await expect(page).toHaveURL('/incidents/reports/process');
  await expect(page.getByLabel('Chuyện gì xảy ra')).toHaveValue('Ống nước bị vỡ');
  expect(asked).toEqual([{ text: 'ống đồi 1 vỡ', audio: null, photo: null }]);
});

test('chụp hóa đơn: phân vào Kho, đồ khác vào Chi phí, lệch tổng thì báo', async ({ page }) => {
  await mockSession(page);
  await mockAssistant(page, BILL);
  await page.route(`${API}/bills`, (route) => route.fulfill({ status: 201 }));
  await page.goto('/ai/assistant/main');
  await page.getByLabel('Chụp hóa đơn').setInputFiles(FILE);

  await expect(page.getByRole('heading', { name: 'Xem lại hóa đơn' })).toBeVisible();
  const npk = page.getByRole('group', { name: /NPK/ });
  const rope = page.getByRole('group', { name: /Dây thừng/ });
  await expect(npk.getByRole('button', { name: 'Kho' })).toHaveAttribute('aria-pressed', 'true');
  await expect(rope.getByRole('button', { name: 'Chi phí' })).toHaveAttribute(
    'aria-pressed',
    'true',
  );
  // Cộng các dòng là 1.800.000, hóa đơn ghi 1.900.000
  await expect(page.getByText('Hai số này khác nhau')).toBeVisible();
  await npk.getByLabel('Đơn giá').fill('850.000');
  await expect(npk.getByText('khác với số lượng x đơn giá')).toBeVisible();
  await expect(page.getByText('Hai số này khác nhau')).toHaveCount(0);
  await expectAccessible(page);

  const saving = page.waitForRequest(`${API}/bills`);
  await page.getByRole('button', { name: 'Lưu hóa đơn' }).click();
  const requestId = expect.stringMatching(/^[0-9a-f-]{36}$/) as string;
  expect((await saving).postDataJSON()).toEqual({
    boughtOn: '2026-12-27',
    items: [
      {
        target: 'stock',
        requestId,
        name: 'NPK 16-16-8',
        supplyId: 'npk',
        category: 'fertilizer',
        unit: 'bao',
        quantity: '2',
        unitPrice: '850000',
      },
      { target: 'expense', requestId, name: 'Dây thừng', amount: '200000' },
    ],
  });
  await expect(page.getByText('Đã lưu hóa đơn.')).toBeVisible();
});

test('AI chưa hiểu thì nói rõ, không có micro thì chỉ cách gõ', async ({ page }) => {
  await mockSession(page);
  await mockAssistant(page, { kind: 'unclear', heard: 'à ờ' });
  await page.addInitScript(() => {
    navigator.mediaDevices.getUserMedia = () => Promise.reject(new Error('Không có micro'));
  });
  await page.goto('/ai/assistant/main');
  await page.getByRole('button', { name: 'Bấm để nói' }).click();
  await expect(page.getByRole('alert')).toContainText('Không dùng được micro');

  await page.getByLabel('Hoặc gõ vào đây').fill('à ờ');
  await page.getByRole('button', { name: 'Gửi AI' }).click();
  await expect(page.getByRole('alert')).toContainText('AI chưa hiểu cần làm gì');
  await expect(page.getByRole('alert')).toContainText('à ờ');
});

test('chưa có khóa AI thì khóa nút, không có quyền thì không thấy nút Nói AI', async ({ page }) => {
  await mockSession(page);
  await page.route(`${API}/options`, (route) =>
    route.fulfill({ json: { isEnabled: false, supplies: [] } }),
  );
  await page.goto('/ai/assistant/main');
  await expect(page.getByText('Chưa có khóa Gemini')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Bấm để nói' })).toBeDisabled();
  await expectAccessible(page);

  await mockSession(page, {
    ...ADMIN,
    permissions: { ...ADMIN.permissions, 'ai.assistant': undefined },
  });
  await page.goto('/overview/dashboard/main');
  await expect(page.getByRole('heading', { level: 1 }).first()).toBeVisible();
  await expect(page.getByRole('link', { name: 'Nói AI' })).toHaveCount(0);
});

test('chọn model cho từng loại việc, chỉ gửi loại đã đổi', async ({ page }) => {
  await mockSession(page);
  const models = ['voice', 'bill', 'label', 'advice', 'pest'].map((task) => ({
    task,
    model: 'model-nho',
  }));
  await page.route('**/api/settings/ai-models', (route) =>
    route.fulfill({ json: { isEnabled: true, models, available: ['model-nho', 'model-lon'] } }),
  );
  const sent: string[] = [];
  await page.route('**/api/settings/ai-models/*', (route) => {
    const { model } = route.request().postDataJSON() as { model: string };
    sent.push(`${route.request().url().split('/').pop()} ${model}`);
    return route.fulfill({ status: 204 });
  });
  await page.goto('/settings/menu/main');
  await page.getByRole('link', { name: 'Model AI' }).click();
  await page.getByLabel('Đọc ảnh hóa đơn').selectOption('model-lon');
  await expectAccessible(page);
  await page.getByRole('button', { name: 'Lưu' }).click();

  await expect(page.getByText('Đã lưu.')).toBeVisible();
  expect(sent).toEqual(['bill model-lon']);
});
