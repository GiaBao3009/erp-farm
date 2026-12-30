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
    'farm.farm-logs': ALL,
    'farm.guides': ALL,
    'weather.forecast': ALL,
    'warehouse.stock': ALL,
    'warehouse.prices': ALL,
    'labor.attendance': ALL,
    'labor.work-orders': ALL,
    'labor.staff': ALL,
    'labor.salaries': ALL,
    'finance.expenses': ALL,
    'finance.labor-costs': ALL,
    'finance.supply-costs': ALL,
    'capital.ledger': ALL,
    'capital.payables': ALL,
    'pests.diagnoses': ALL,
    'incidents.reports': ALL,
    'ai.assistant': ALL,
    'settings.users': ALL,
    'settings.permission-groups': ALL,
    'settings.ai-models': ALL,
  },
};

export const EMPTY_DASHBOARD = {
  date: '2026-12-27',
  hills: [1, 2, 3, 4, 5].map((number) => ({
    id: `hill-${number}`,
    name: `Đồi ${number}`,
    mapNumber: number,
    // Đồi 5 chưa canh tác
    activePlotCount: number === 5 ? 0 : 1,
  })),
  location: null as object | null,
  imageryKey: null as string | null,
  labor: {
    peopleCount: 0,
    today: [] as object[],
  },
  payroll: { unpricedCount: 0, unpaidCount: 0 },
  lowSupplies: [] as object[],
  suggestions: [] as object[],
  weeklyAdviceCount: 0,
  openIncidents: [] as object[],
  quarantines: [] as object[],
  loansDue: [] as object[],
  payablesDue: [] as object[],
};

const EMPTY_CAPITAL = {
  totals: [],
  fundLeft: '0',
  cashLeft: '0',
  bankLeft: '0',
  farmCost: '0',
  loanLeft: '0',
  depositLeft: '0',
  advanceLeft: '0',
  memberAdvanceLeft: '0',
  memberDebts: [],
  members: [],
  lenders: [],
};

const EMPTY_HISTORY = { date: '2026-12-27', recent: [], timeline: [] };

// Giả lập người đã đăng nhập, không cần chạy BE.
export async function mockSession(page: Page, user: object = ADMIN): Promise<void> {
  await page.route('**/api/auth/me', (route) => route.fulfill({ json: user }));
  await page.route('**/api/health', (route) => route.fulfill({ json: { status: 'ok' } }));
  await page.route('**/api/weather/forecast', (route) => route.fulfill({ json: null }));
  await page.route('**/api/overview/dashboard', (route) =>
    route.fulfill({ json: EMPTY_DASHBOARD }),
  );
  await page.route('**/api/overview/dashboard/history', (route) =>
    route.fulfill({ json: EMPTY_HISTORY }),
  );
  // Danh sách rỗng mặc định, test nào cần dữ liệu thì khai báo lại sau hàm này
  await page.route('**/api/farm/plots', (route) => route.fulfill({ json: [] }));
  await page.route('**/api/incidents/reports/open-count', (route) =>
    route.fulfill({ json: { count: 0 } }),
  );
  await page.route('**/api/farm/guides', (route) =>
    route.fulfill({ json: { stages: [], tasks: [], hills: [], progress: [] } }),
  );
  await page.route('**/api/farm/guides/advice', (route) =>
    route.fulfill({ json: { isEnabled: true, weekly: null } }),
  );
  await page.route('**/api/farm/plots/today', (route) =>
    route.fulfill({ json: { workers: [], staff: [] } }),
  );
  await page.route('**/api/farm/farm-logs?*', (route) =>
    route.fulfill({ json: { items: [], hasMore: false } }),
  );
  await page.route('**/api/farm/farm-logs/options', (route) =>
    route.fulfill({ json: { plots: [], supplies: [], lastSprays: [] } }),
  );
  await page.route('**/api/warehouse/stock', (route) =>
    route.fulfill({
      json: {
        receiptsToday: 0,
        issuesToday: 0,
        value: { total: '0', unpricedCount: 0 },
        supplies: [],
      },
    }),
  );
  await page.route('**/api/warehouse/stock/moa-ingredients', (route) =>
    route.fulfill({ json: [] }),
  );
  await page.route('**/api/warehouse/stock/plots', (route) => route.fulfill({ json: [] }));
  await page.route('**/api/warehouse/stock/movements?*', (route) =>
    route.fulfill({ json: { items: [], hasMore: false } }),
  );
  await page.route('**/api/finance/expenses?*', (route) =>
    route.fulfill({ json: { items: [], hasMore: false } }),
  );
  await page.route('**/api/finance/expenses/summary?*', (route) =>
    route.fulfill({
      json: {
        total: '0',
        previousTotal: null,
        changePercent: null,
        labor: { amount: '0', count: 0 },
        salaries: { amount: '0', count: 0 },
        supplies: { amount: '0', count: 0, unpricedCount: 0 },
        otherAmount: '0',
        otherCount: 0,
      },
    }),
  );
  await page.route('**/api/finance/labor-costs?*', (route) =>
    route.fulfill({
      json: {
        doneCount: 0,
        doneAmount: '0',
        paidAmount: '0',
        unpaidAmount: '0',
        unpricedCount: 0,
        workers: [],
      },
    }),
  );
  await page.route('**/api/labor/staff/plots', (route) => route.fulfill({ json: [] }));
  await page.route('**/api/labor/staff?*', (route) => route.fulfill({ json: [] }));
  await page.route('**/api/labor/salaries?*', (route) =>
    route.fulfill({ json: { total: '0', paid: '0', unpaid: '0', items: [] } }),
  );
  await page.route('**/api/capital/ledger?*', (route) =>
    route.fulfill({ json: { items: [], hasMore: false } }),
  );
  await page.route('**/api/capital/ledger/summary', (route) =>
    route.fulfill({ json: EMPTY_CAPITAL }),
  );
  await page.route('**/api/capital/ledger/loans', (route) => route.fulfill({ json: [] }));
  await page.route('**/api/capital/payables', (route) =>
    route.fulfill({ json: { left: '0', items: [] } }),
  );
  await page.route('**/api/capital/ledger/month?*', (route) =>
    route.fulfill({ json: { opening: '0', income: '0', spending: '0', closing: '0' } }),
  );
  await page.route('**/api/finance/supply-costs?*', (route) =>
    route.fulfill({ json: { boughtAmount: '0', usedAmount: '0', bought: [], hills: [] } }),
  );
  await page.route('**/api/pests/diagnoses?*', (route) =>
    route.fulfill({ json: { items: [], hasMore: false } }),
  );
  await page.route('**/api/pests/diagnoses/plots', (route) => route.fulfill({ json: [] }));
  await page.route('**/api/incidents/reports?*', (route) =>
    route.fulfill({ json: { items: [], hasMore: false } }),
  );
  await page.route('**/api/incidents/reports/plots', (route) => route.fulfill({ json: [] }));
  await page.route('**/api/ai/assistant/options', (route) =>
    route.fulfill({ json: { isEnabled: true, supplies: [] } }),
  );
  await page.route('**/api/settings/ai-models', (route) =>
    route.fulfill({ json: { isEnabled: false, models: [], available: [] } }),
  );
  await page.route('**/api/labor/attendance', (route) => route.fulfill({ json: [] }));
  await page.route('**/api/labor/work-orders/open-amounts', (route) => route.fulfill({ json: [] }));
  await page.route('**/api/labor/work-orders/wages', (route) =>
    route.fulfill({
      json: {
        dueTotal: '0',
        jobs: { dueAmount: '0', dueCount: 0, lateCount: 0, unpricedCount: 0, doingCount: 0 },
        salaryDueAmount: '0',
        salaries: { due: [], unrated: [], paid: [] },
        paidThisMonth: '0',
      },
    }),
  );
  await page.route('**/api/labor/work-orders?*', (route) =>
    route.fulfill({ json: { items: [], hasMore: false } }),
  );
}

// Không tràn ngang trên màn hình đang mở.
// Trang bị kéo ngang mấy điểm ảnh. Trang vừa khít mà có chữ tràn khỏi khung chứa nó thì báo chữ đó
export function horizontalOverflow(page: Page): Promise<number | string> {
  return page.evaluate(() => {
    const root = document.documentElement;
    const overflow = root.scrollWidth - root.clientWidth;
    if (overflow) return overflow;
    // Hình vẽ, và chữ chỉ dành cho trình đọc màn hình
    const isSkipped = (element: Element | null): boolean =>
      element !== null &&
      (element.matches('svg') ||
        getComputedStyle(element).clipPath !== 'none' ||
        isSkipped(element.parentElement));

    const spilled: string[] = [];
    const texts = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    while (texts.nextNode()) {
      const text = texts.currentNode;
      if (!text.textContent?.trim() || isSkipped(text.parentElement)) continue;
      const range = document.createRange();
      range.selectNodeContents(text);
      const box = range.getBoundingClientRect();
      if (box.width === 0) continue;
      for (let parent = text.parentElement; parent; parent = parent.parentElement) {
        const style = getComputedStyle(parent);
        // Vùng vuốt ngang hoặc cắt chữ bằng dấu ba chấm là cố ý
        if (style.overflowX !== 'visible' || style.position === 'fixed') break;
        if (style.display === 'inline' || style.display === 'contents') continue;
        const frame = parent.getBoundingClientRect();
        if (box.right > frame.right + 1 || box.left < frame.left - 1) {
          const place = `${parent.tagName.toLowerCase()}.${parent.className}`;
          spilled.push(`${text.textContent.trim().slice(0, 40)} (${place})`);
          break;
        }
      }
    }
    return spilled.length > 0 ? `Chữ tràn khung: ${spilled.join(' | ')}` : 0;
  });
}

// Người không xem được Tổng quan: Cài đặt là một trang riêng, điện thoại có nút Thêm
export const NO_OVERVIEW = {
  ...ADMIN,
  permissions: Object.fromEntries(
    Object.entries(ADMIN.permissions).filter(([code]) => code !== 'overview.dashboard'),
  ),
};
