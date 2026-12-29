// Mã màn hình, gửi lên BE trong header x-screen-code.
// Phải trùng với backend/src/auth/screen.rs. Mã là <mảng>.<module>, trùng đường dẫn URL.
export type ScreenCode =
  | 'overview.dashboard'
  | 'farm.plots'
  | 'farm.farm-logs'
  | 'farm.guides'
  | 'weather.forecast'
  | 'warehouse.stock'
  // Không có màn hình riêng: thấy và ghi được giá mua trong kho
  | 'warehouse.prices'
  | 'labor.attendance'
  | 'labor.work-orders'
  | 'labor.staff'
  // Không có quyền xem lương thì trang Chi phí cũng không gồm lương
  | 'labor.salaries'
  | 'finance.expenses'
  | 'finance.labor-costs'
  | 'finance.supply-costs'
  | 'capital.ledger'
  | 'capital.payables'
  | 'pests.diagnoses'
  | 'incidents.reports'
  | 'ai.assistant'
  | 'settings.users'
  | 'settings.permission-groups'
  | 'settings.ai-models';

export const SCREEN_HEADER = 'x-screen-code';

// Gọi API của mục khác với mục đang mở. BE vẫn kiểm tra người dùng có quyền ở mục đó
export function asScreen(screenCode: ScreenCode): Record<string, string> {
  return { [SCREEN_HEADER]: screenCode };
}

export type Action = 'view' | 'create' | 'update' | 'delete';

export type ActionSet = Record<Action, boolean>;

export type ScreenPermissions = Partial<Record<ScreenCode, ActionSet>>;
