import { inject } from '@angular/core';
import { RedirectFunction } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { VI } from '~/shared/i18n/vi';
import { IconName } from '~/shared/icon/icon';
import { ScreenCode } from '~/shared/screen-code';

export interface MenuModule {
  link: string;
  // Chữ trên thanh chuyển màn hình, chỉ cần khi mảng có từ 2 module
  title?: string;
  screenCode: ScreenCode;
  // Có quyền này thì không cần mục này nữa: nội dung đã nằm trong mục kia
  mergedInto?: ScreenCode;
}

export interface MenuArea {
  icon: IconName;
  title: string;
  link: string;
  // Tên ngắn ở hàng biểu tượng trên điện thoại, không có thì dùng title
  shortTitle?: string;
  // Một dòng nói trong mục có gì, hiện ở trang Thêm. Không có thì mục đã có nút dưới đáy
  note?: string;
  modules: readonly MenuModule[];
}

// Menu của app. Link trùng đường dẫn folder trong app-core: /farm/plots/get-list
// là app-core/farm/plots/get-list. screenCode là mã phân quyền của module.
// Mảng chỉ hiện khi người dùng được xem ít nhất 1 module trong đó.
export const MENU: readonly MenuArea[] = [
  {
    icon: 'overview',
    title: VI.nav.overview,
    link: '/overview',
    modules: [{ link: '/overview/dashboard', screenCode: 'overview.dashboard' }],
  },
  {
    icon: 'farm',
    title: VI.nav.farm,
    shortTitle: VI.nav.farmShort,
    link: '/farm',
    note: VI.more.farm,
    modules: [
      { link: '/farm/plots', title: VI.farm.tab, screenCode: 'farm.plots' },
      // Hy chốt 30/12/2026: Sự cố nằm trong Đồi canh tác. Đường dẫn và mã quyền giữ nguyên
      {
        link: '/incidents/reports',
        title: VI.incidents.title,
        screenCode: 'incidents.reports',
      },
      { link: '/farm/farm-logs', title: VI.farmLogs.tab, screenCode: 'farm.farm-logs' },
    ],
  },
  {
    icon: 'stock',
    title: VI.nav.warehouse,
    link: '/warehouse',
    note: VI.more.warehouse,
    modules: [{ link: '/warehouse/stock', screenCode: 'warehouse.stock' }],
  },
  {
    icon: 'labor',
    title: VI.nav.labor,
    link: '/labor',
    modules: [
      {
        link: '/labor/attendance',
        title: VI.attendance.title,
        screenCode: 'labor.attendance',
      },
      {
        link: '/labor/staff',
        title: VI.staff.title,
        screenCode: 'labor.staff',
        mergedInto: 'labor.attendance',
      },
    ],
  },
  // Hy chốt 30/12/2026: tiền công nằm ở Chi phí. Đường dẫn và mã quyền vẫn là labor/work-orders
  {
    icon: 'finance',
    title: VI.nav.finance,
    link: '/finance',
    note: VI.more.finance,
    modules: [
      { link: '/finance/expenses', title: VI.expenses.title, screenCode: 'finance.expenses' },
      {
        link: '/labor/work-orders',
        title: VI.workOrders.title,
        screenCode: 'labor.work-orders',
      },
      {
        link: '/labor/salaries',
        title: VI.salaries.title,
        screenCode: 'labor.salaries',
        mergedInto: 'labor.work-orders',
      },
      {
        link: '/finance/labor-costs',
        title: VI.laborCosts.title,
        screenCode: 'finance.labor-costs',
        mergedInto: 'labor.work-orders',
      },
      {
        link: '/finance/supply-costs',
        title: VI.supplyCosts.title,
        screenCode: 'finance.supply-costs',
      },
    ],
  },
  {
    icon: 'capital',
    title: VI.nav.capital,
    link: '/capital',
    note: VI.more.capital,
    modules: [
      { link: '/capital/overview', title: VI.capital.tab, screenCode: 'capital.ledger' },
      { link: '/capital/ledger', title: VI.book.title, screenCode: 'capital.ledger' },
      { link: '/capital/payables', title: VI.payables.title, screenCode: 'capital.payables' },
    ],
  },
  // Thời tiết không nằm trong menu: bấm khối thời tiết ở Tổng quan để mở.
  // Hy chốt 29/12/2026: Cẩm nang nằm chung menu với Sâu bệnh. Đường dẫn và mã quyền vẫn là farm/guides
  {
    icon: 'camera',
    title: VI.nav.pests,
    link: '/pests',
    note: VI.more.pests,
    modules: [
      { link: '/farm/guides', title: VI.guides.title, screenCode: 'farm.guides' },
      { link: '/pests/diagnoses', title: VI.pests.title, screenCode: 'pests.diagnoses' },
      // Chỉ để xem, ai xem được Sâu bệnh thì xem được Thư viện
      { link: '/pests/library', title: VI.library.title, screenCode: 'pests.diagnoses' },
    ],
  },
];

// Nói AI là một nút riêng, không nằm trong menu
export const ASSISTANT_LINK = '/ai/assistant/main';

// Hy chốt 30/12/2026: menu điện thoại có 3 nút Tổng quan, Nói AI, Chấm công. Các mục khác là hàng
// biểu tượng ở Tổng quan. Ai không xem được Tổng quan thì nút đầu là Thêm, mở trang này.
export const MORE_LINK = '/settings/more/main';

// Cài đặt là pop-up ở Tổng quan. Chỉ người không xem được Tổng quan mới thấy trang này trong menu.
export const SETTINGS_LINK = '/settings/menu/main';

// Mục menu đang mở. Tìm theo module vì một module có thể nằm ở menu của mảng khác
export function findArea(url: string): MenuArea | undefined {
  return MENU.find(({ modules }) => modules.some(({ link }) => url.startsWith(`${link}/`)));
}

// Mở app: vào module đầu tiên được xem.
export const redirectToHome: RedirectFunction = () => firstAllowedLink(MENU);

// Mở /farm: vào module đầu tiên của mảng mà người dùng được xem.
export function redirectToArea(link: string): RedirectFunction {
  return () => firstAllowedLink(MENU.filter((area) => area.link === link));
}

async function firstAllowedLink(areas: readonly MenuArea[]): Promise<string> {
  const auth = inject(AuthService);
  await auth.load();
  const allowed = areas
    .flatMap((area) => area.modules)
    .find((module) => auth.can(module.screenCode, 'view'));
  return allowed?.link ?? SETTINGS_LINK;
}
