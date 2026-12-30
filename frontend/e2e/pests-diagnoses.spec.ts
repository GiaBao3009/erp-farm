import AxeBuilder from '@axe-core/playwright';
import { expect, Page, test } from '@playwright/test';

import { ADMIN, horizontalOverflow, mockSession } from './session';

// Ảnh PNG 1 x 1 điểm
const PNG = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==',
  'base64',
);
const FILE = { name: 'la.png', mimeType: 'image/png', buffer: PNG };
const SAVED = {
  id: 'photo-1',
  plotName: 'Lô 1',
  hillName: 'Đồi 1',
  note: 'Lá vàng từ mép',
  thumbnail: '',
  createdByName: 'Quản trị',
  createdAt: '2026-12-28T01:15:00Z',
  isAsked: false,
  guesses: [] as object[],
  sampleCount: 0,
  disease: '',
  isUnsure: false,
  isRight: null as boolean | null,
  verifiedByName: null as string | null,
  verifiedAt: null as string | null,
  hillId: 'hill-1',
  treatment: null as object | null,
};
const SUMMARY = { isEnabled: false, checkedCount: 0, rightCount: 0, waitingCount: 1 };

async function openScreen(page: Page, items: object[] = [], summary = SUMMARY): Promise<void> {
  await page.route('**/api/pests/diagnoses?*', (route) =>
    route.fulfill({ json: { items, hasMore: false } }),
  );
  await page.route('**/api/pests/diagnoses/plots', (route) =>
    route.fulfill({ json: [{ id: 'plot-1', name: 'Lô 1', hillName: 'Đồi 1' }] }),
  );
  await page.route('**/api/pests/diagnoses/summary', (route) => route.fulfill({ json: summary }));
  await page.route('**/api/pests/diagnoses/successes', (route) => route.fulfill({ json: [] }));
  await page.route('**/api/pests/diagnoses/*/medicines', (route) =>
    route.fulfill({ json: { inStock: [], lastGroups: [] } }),
  );
  await page.goto('/pests/diagnoses/get-list');
}

async function expectAccessible(page: Page): Promise<void> {
  expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
  expect(await horizontalOverflow(page)).toBe(0);
}

test('chụp ảnh rồi lưu, mất sóng thì bấm Lưu lại vẫn một mã', async ({ page }) => {
  await mockSession(page);
  await openScreen(page);
  const sent: Record<string, string>[] = [];
  await page.route('**/api/pests/diagnoses', (route) => {
    sent.push(route.request().postDataJSON());
    return sent.length === 1 ? route.abort() : route.fulfill({ status: 201, json: 'photo-1' });
  });

  await expect(page.getByText('Chưa có ảnh nào')).toBeVisible();
  await page.getByLabel('Chụp ở đồi nào').selectOption({ label: 'Đồi 1' });
  await page.getByLabel('Chụp / chọn ảnh').setInputFiles(FILE);
  await expect(page.getByRole('img', { name: 'Ảnh vừa chọn' })).toBeVisible();
  await page.getByLabel('Dấu hiệu nhìn thấy').fill('Đốm nâu');
  await expectAccessible(page);

  await page.getByRole('button', { name: 'Lưu ảnh' }).click();
  await expect(page.getByRole('alert')).toContainText('Không kết nối được máy chủ');
  await page.getByRole('button', { name: 'Lưu ảnh' }).click();
  await expect(page.getByRole('img', { name: 'Ảnh vừa chọn' })).toBeHidden();

  expect(sent).toHaveLength(2);
  expect(sent[1]['requestId']).toBe(sent[0]['requestId']);
  expect(sent[1]).toMatchObject({ plotId: 'plot-1', note: 'Đốm nâu' });
  // Gửi đi là JPEG, kể cả khi chọn ảnh PNG
  expect(sent[1]['photo']).toMatch(/^\/9j\//);
  expect(sent[1]['thumbnail']).toMatch(/^\/9j\//);
});

test('chọn file không phải ảnh thì báo, không hiện nút lưu', async ({ page }) => {
  await mockSession(page);
  await openScreen(page);

  await page
    .getByLabel('Chụp / chọn ảnh')
    .setInputFiles({ name: 'a.txt', mimeType: 'text/plain', buffer: Buffer.from('chữ') });

  await expect(page.getByRole('alert')).toContainText('Không đọc được ảnh này');
  await expect(page.getByRole('button', { name: 'Lưu ảnh' })).toBeHidden();
});

test('xem lại ảnh lớn, lọc theo thời gian, xóa có hỏi lại', async ({ page }) => {
  await mockSession(page);
  await openScreen(page, [SAVED]);
  let deleted = 0;
  await page.route('**/api/pests/diagnoses/photo-1/photo', (route) =>
    route.fulfill({ contentType: 'image/png', body: PNG }),
  );
  await page.route('**/api/pests/diagnoses/photo-1', (route) => {
    deleted += 1;
    return route.fulfill({ status: 204 });
  });

  const item = page.getByRole('button', { name: /Lá vàng từ mép/ });
  await expect(item).toContainText('Đồi 1');
  await expect(item).toContainText('08:15 28/12/2026');
  await item.click();
  await expect(page.getByRole('img', { name: 'Ảnh chụp chỗ nghi bị sâu bệnh' })).toBeVisible();
  await expectAccessible(page);

  const request = page.waitForRequest(/diagnoses\?.*days=90/);
  await page.getByLabel('Thời gian').selectOption('90 ngày');
  await request;

  await page.getByRole('button', { name: 'Xóa ảnh' }).click();
  expect(deleted).toBe(0);
  await page.getByRole('button', { name: 'Xóa', exact: true }).click();
  await expect.poll(() => deleted).toBe(1);
});

test('chỉ được xem thì không có khối chụp ảnh và nút xóa', async ({ page }) => {
  const view = { view: true, create: false, update: false, delete: false };
  await mockSession(page, { ...ADMIN, permissions: { 'pests.diagnoses': view } });
  await openScreen(page, [SAVED]);

  await page.getByRole('button', { name: /Lá vàng từ mép/ }).click();
  await expect(page.getByText('Người chụp: Quản trị')).toBeVisible();
  await expect(page.getByLabel('Chụp / chọn ảnh')).toBeHidden();
  await expect(page.getByRole('button', { name: 'Xóa ảnh' })).toBeHidden();
  await expect(page.getByRole('group', { name: 'Bệnh thật là gì?' })).toHaveCount(0);
});

test('lưu xong AI nêu bệnh nghi ngờ, ghi AI sai và bệnh thật', async ({ page }) => {
  await mockSession(page);
  let item = { ...SAVED };
  await page.route('**/api/pests/diagnoses', (route) =>
    route.fulfill({ status: 201, json: 'photo-1' }),
  );
  await openScreen(page, [], { ...SUMMARY, isEnabled: true });
  await page.route('**/api/pests/diagnoses?*', (route) =>
    route.fulfill({ json: { items: [item], hasMore: false } }),
  );
  await page.route('**/api/pests/diagnoses/photo-1/photo', (route) =>
    route.fulfill({ contentType: 'image/png', body: PNG }),
  );
  await page.route('**/api/pests/diagnoses/photo-1/guesses', (route) => {
    item = {
      ...item,
      isAsked: true,
      sampleCount: 2,
      guesses: [
        { disease: 'Thán thư', check: 'Đốm nâu có vòng lồng nhau.' },
        { disease: 'Đốm rong', check: '' },
      ],
    };
    return route.fulfill({ status: 204 });
  });
  const sent: object[] = [];
  await page.route('**/api/pests/diagnoses/photo-1/disease', (route) => {
    const body = route.request().postDataJSON() as { disease: string | null };
    sent.push(body);
    item = {
      ...item,
      disease: body.disease ?? '',
      isUnsure: !body.disease,
      isRight: body.disease ? body.disease === 'Thán thư' : null,
      verifiedByName: 'Quản trị',
      verifiedAt: '2026-12-29T01:00:00Z',
    };
    return route.fulfill({ status: 204 });
  });

  await page.getByLabel('Chụp / chọn ảnh').setInputFiles(FILE);
  await page.getByRole('button', { name: 'Lưu ảnh' }).click();

  // Ảnh vừa lưu tự mở, AI đoán xong thì hỏi lại người ở vườn
  await expect(page.getByText('Kiểm tra lại: Đốm nâu có vòng lồng nhau.')).toBeVisible();
  await expect(page.getByText('Đã so với 2 ảnh đã rõ bệnh của vườn.')).toBeVisible();
  await expect(page.getByRole('group', { name: 'có đúng là Thán thư?' })).toBeVisible();
  await expectAccessible(page);

  await page.getByRole('button', { name: 'Chưa rõ', exact: true }).click();
  await expect(page.getByText('Chưa rõ, xem lại sau')).toBeVisible();

  // Sai thì phải chọn bệnh thật, không có lại bệnh AI vừa nói sai
  await page.getByRole('button', { name: 'Sai', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Thán thư', exact: true })).toHaveCount(0);
  await page.getByRole('button', { name: 'Lưu bệnh thật' }).click();
  await expect(page.getByRole('alert')).toContainText('Chọn hoặc ghi tên bệnh');
  await page.getByRole('button', { name: 'Bệnh khác' }).click();
  await page.getByLabel('Tên bệnh').fill('Khô cành');
  await expectAccessible(page);
  await page.getByRole('button', { name: 'Lưu bệnh thật' }).click();
  await expect(page.getByText('AI sai, bệnh thật: Khô cành')).toBeVisible();

  await page.getByRole('button', { name: 'Sửa tên bệnh' }).click();
  await page.getByRole('button', { name: 'Đúng', exact: true }).click();
  await expect(page.getByText('AI đúng: Thán thư')).toBeVisible();
  expect(sent).toEqual([{ disease: null }, { disease: 'Khô cành' }, { disease: 'Thán thư' }]);

  // Ảnh đã rõ bệnh thì xóa phải báo trước
  await page.getByRole('button', { name: 'Xóa ảnh' }).click();
  await expect(page.getByText('đang dùng để AI so')).toBeVisible();
});

test('đếm AI đoán đúng, lọc ảnh chờ kiểm tra', async ({ page }) => {
  await mockSession(page);
  await openScreen(page, [SAVED], {
    isEnabled: true,
    checkedCount: 4,
    rightCount: 3,
    waitingCount: 1,
  });
  await expect(page.getByText('Đúng 3/4 ảnh')).toBeVisible();
  const request = page.waitForRequest(/diagnoses\?.*state=waiting/);
  await page.getByRole('button', { name: 'Chờ kiểm tra (1)' }).click();
  await request;
  await expectAccessible(page);
});

test('rõ bệnh thì hiện cách xử lý, ghi kết quả, đổi tên bệnh có hỏi lại', async ({ page }) => {
  await mockSession(page);
  let item = {
    ...SAVED,
    disease: 'Nứt thân xì mủ',
    verifiedByName: 'Quản trị' as string | null,
    verifiedAt: '2026-12-29T01:00:00Z' as string | null,
  };
  const sent: object[] = [];
  await openScreen(page);
  await page.route('**/api/pests/diagnoses?*', (route) =>
    route.fulfill({ json: { items: [item], hasMore: false } }),
  );
  await page.route('**/api/pests/diagnoses/successes', (route) =>
    route.fulfill({
      json: [
        {
          id: 'photo-2',
          hillName: 'Đồi 3',
          sign: 'Thân chảy nhựa',
          thumbnail: PNG.toString('base64'),
          createdAt: '2026-12-24T01:00:00Z',
          disease: 'nứt thân xì mủ',
          treatment: { outcome: 'cured', steps: ['Tỉa cành'], note: '', group: 'none' },
        },
      ],
    }),
  );
  await page.route('**/api/pests/diagnoses/*/medicines', (route) =>
    route.fulfill({
      json: { inStock: [['FRAC 4', 'FRAC M03'], ['FRAC P07']], lastGroups: ['FRAC P07'] },
    }),
  );
  await page.route('**/api/pests/diagnoses/photo-1/photo', (route) =>
    route.fulfill({ contentType: 'image/png', body: PNG }),
  );
  await page.route('**/api/pests/diagnoses/photo-1/outcome', (route) => {
    const treatment = route.request().postDataJSON() as object;
    sent.push(treatment);
    item = { ...item, treatment };
    return route.fulfill({ status: 204 });
  });
  await page.route('**/api/pests/diagnoses/photo-1/disease', (route) => {
    const { disease } = route.request().postDataJSON() as { disease: string };
    item = { ...item, disease, treatment: null };
    return route.fulfill({ status: 204 });
  });
  await page.reload();
  await page.getByRole('button', { name: /Lá vàng từ mép/ }).click();

  // Nhóm Kho có, nhóm trùng lần phun trước, vườn mình đã làm
  await expect(page.getByText('FRAC 4 + M03, Kho có')).toBeVisible();
  await expect(page.getByText('Lần phun trước ở Đồi 1 đã dùng FRAC P07.')).toBeVisible();
  await expect(page.getByText('Đồi 3, 24/12/2026: khỏi')).toBeVisible();
  await expect(page.getByRole('link', { name: 'Giao việc', exact: true })).toHaveAttribute(
    'href',
    /hillId=hill-1&taskName=C%E1%BA%A1o/,
  );
  await expectAccessible(page);

  // Thiếu gì báo nấy
  await page.getByRole('button', { name: 'Ghi kết quả' }).click();
  const save = page.getByRole('button', { name: 'Lưu vào Thư viện' });
  const alert = page.getByRole('alert');
  await save.click();
  await expect(alert).toHaveText('Chọn cây ra sao');
  await page.getByRole('button', { name: 'Có đỡ' }).click();
  await save.click();
  await expect(alert).toHaveText('Chọn việc đã làm');
  await page.getByRole('button', { name: 'Làm rãnh cho thoát nước' }).click();
  await save.click();
  await expect(alert).toHaveText('Chọn nhóm thuốc, hoặc Không dùng thuốc');
  await page.getByRole('button', { name: 'Không dùng thuốc' }).click();
  await page.getByLabel('Ghi thêm, nếu có').fill('Làm sáng sớm');
  await expectAccessible(page);
  await save.click();
  await expect(page.getByText('Có đỡ. Đã lưu vào Thư viện, mục Nứt thân xì mủ.')).toBeVisible();
  await expect(page.getByRole('link', { name: 'Xem trong Thư viện' })).toHaveAttribute(
    'href',
    '/pests/library/view/nut-than-xi-mu',
  );
  expect(sent).toEqual([
    {
      outcome: 'better',
      steps: ['Làm rãnh cho thoát nước'],
      note: 'Làm sáng sớm',
      group: 'none',
    },
  ]);

  // Xóa ảnh thì nói rõ mất luôn cách đã lưu
  await page.getByRole('button', { name: 'Xóa ảnh' }).click();
  await expect(page.getByText('cách xử lý đã lưu trong Thư viện cũng mất')).toBeVisible();
  await page.getByRole('button', { name: 'Không xóa' }).click();

  // Đổi tên bệnh thì hỏi lại rồi mới bỏ kết quả
  await page.getByRole('button', { name: 'Sửa tên bệnh, ghi lại từ đầu' }).click();
  await page.getByRole('button', { name: 'Thiếu dinh dưỡng' }).click();
  await page.getByRole('button', { name: 'Lưu bệnh thật' }).click();
  await expect(page.getByText('kết quả xử lý đã ghi sẽ bỏ')).toBeVisible();
  await page.getByRole('button', { name: 'Đúng, đổi' }).click();
  await expect(page.getByText('Chưa có hướng xử lý từ tài liệu tin cậy')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Ghi kết quả' })).toBeVisible();
});

test('cây khỏe thì không hỏi kết quả xử lý', async ({ page }) => {
  await mockSession(page);
  await openScreen(page, [{ ...SAVED, disease: 'Cây khỏe', verifiedAt: '2026-12-29T01:00:00Z' }]);
  await page.getByRole('button', { name: /Lá vàng từ mép/ }).click();
  await expect(page.getByText('Cây khỏe, không cần xử lý.')).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Kết quả xử lý' })).toHaveCount(0);
});
