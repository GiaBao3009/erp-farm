use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    View,
    Create,
    Update,
    Delete,
}

/// Một màn hình có phân quyền. `code` là `<mảng>.<module>`, trùng với `x-screen-code` FE gửi lên
/// và danh sách `SCREEN_CODES` trong `frontend/src/app/shared/screen-code.ts`.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Screen {
    pub code: &'static str,
    /// Các quyền có nghĩa với màn hình này. Màn hình chỉ để xem thì chỉ có `View`.
    pub actions: &'static [Action],
}

const VIEW_ONLY: &[Action] = &[Action::View];
const NO_CREATE_DELETE: &[Action] = &[Action::View, Action::Update];
const NO_DELETE: &[Action] = &[Action::View, Action::Create, Action::Update];
const NO_UPDATE: &[Action] = &[Action::View, Action::Create, Action::Delete];
const ALL: &[Action] = &[Action::View, Action::Create, Action::Update, Action::Delete];

const fn screen(code: &'static str, actions: &'static [Action]) -> Screen {
    Screen { code, actions }
}

pub const OVERVIEW_DASHBOARD: Screen = screen("overview.dashboard", VIEW_ONLY);
pub const FARM_PLOTS: Screen = screen("farm.plots", ALL);
/// Quyền Thêm gồm cả tự trừ kho, quyền Xóa gồm cả trả hàng lại kho.
pub const FARM_FARM_LOGS: Screen = screen("farm.farm-logs", NO_UPDATE);
/// Cẩm nang. Sửa gồm cả đổi giai đoạn của đồi.
pub const FARM_GUIDES: Screen = screen("farm.guides", ALL);
pub const WEATHER_FORECAST: Screen = screen("weather.forecast", VIEW_ONLY);
/// Kho vật tư. Không có quyền `WAREHOUSE_PRICES` thì API không trả về tiền. Quyền Xóa gồm cả hủy phiếu nhập, xuất.
pub const WAREHOUSE_STOCK: Screen = screen("warehouse.stock", ALL);
/// Không phải màn hình riêng: ai có quyền này thì thấy và ghi được giá mua trong kho.
pub const WAREHOUSE_PRICES: Screen = screen("warehouse.prices", VIEW_ONLY);
/// Có tiền: chỉ xem và ghi tiền. Thêm, xóa việc nằm ở màn hình điểm danh.
pub const LABOR_WORK_ORDERS: Screen = screen("labor.work-orders", NO_CREATE_DELETE);
/// Tổ trưởng dùng màn hình này. API của nó không được trả về tiền.
pub const LABOR_ATTENDANCE: Screen = screen("labor.attendance", ALL);
/// Nhân sự làm thường xuyên. Quyền Sửa gồm cả chấm công, quyền Xóa là cho nghỉ hẳn. API của nó không được trả về tiền.
pub const LABOR_STAFF: Screen = screen("labor.staff", ALL);
/// Lương nhân sự. Thêm là trả lương, Sửa là đặt mức lương, Xóa là hủy lần trả bấm nhầm.
/// Không có quyền Xem ở đây thì trang Chi phí không gồm lương.
pub const LABOR_SALARIES: Screen = screen("labor.salaries", ALL);
pub const FINANCE_EXPENSES: Screen = screen("finance.expenses", ALL);
/// Tiền công của từng thợ, chỉ xem.
pub const FINANCE_LABOR_COSTS: Screen = screen("finance.labor-costs", VIEW_ONLY);
/// Vật tư đã mua, đã dùng theo đồi. Có tiền, chỉ xem.
pub const FINANCE_SUPPLY_COSTS: Screen = screen("finance.supply-costs", VIEW_ONLY);
/// Vốn, nợ vay. Hy và nhóm Cổ đông góp vốn.
pub const CAPITAL_LEDGER: Screen = screen("capital.ledger", ALL);
/// Khoản còn phải trả: tiền đất, vật tư mua chịu. Thêm gồm cả ghi một lần trả.
pub const CAPITAL_PAYABLES: Screen = screen("capital.payables", ALL);
/// Ảnh sâu bệnh: chụp, hỏi AI, xem lại, xóa. Sửa là ghi bệnh thật.
pub const PESTS_DIAGNOSES: Screen = screen("pests.diagnoses", ALL);
/// Sổ sự cố. Sửa là đánh dấu đã xử lý hoặc mở lại.
pub const INCIDENTS_REPORTS: Screen = screen("incidents.reports", ALL);
/// Nói AI. AI chỉ soạn nháp, lưu vào đâu thì cần quyền Thêm ở màn hình đó.
pub const AI_ASSISTANT: Screen = screen("ai.assistant", VIEW_ONLY);
/// Chọn model AI, ảnh hưởng tới tiền trả Google.
pub const SETTINGS_AI_MODELS: Screen = screen("settings.ai-models", NO_CREATE_DELETE);
/// Người dùng không xóa mà chỉ khóa, để giữ lịch sử sổ sách.
pub const SETTINGS_USERS: Screen = screen("settings.users", NO_DELETE);
pub const SETTINGS_PERMISSION_GROUPS: Screen = screen("settings.permission-groups", ALL);

pub const SCREENS: &[Screen] = &[
    OVERVIEW_DASHBOARD,
    FARM_PLOTS,
    FARM_FARM_LOGS,
    FARM_GUIDES,
    WEATHER_FORECAST,
    WAREHOUSE_STOCK,
    WAREHOUSE_PRICES,
    LABOR_ATTENDANCE,
    LABOR_WORK_ORDERS,
    LABOR_STAFF,
    LABOR_SALARIES,
    FINANCE_EXPENSES,
    FINANCE_LABOR_COSTS,
    FINANCE_SUPPLY_COSTS,
    CAPITAL_LEDGER,
    CAPITAL_PAYABLES,
    PESTS_DIAGNOSES,
    INCIDENTS_REPORTS,
    AI_ASSISTANT,
    SETTINGS_AI_MODELS,
    SETTINGS_USERS,
    SETTINGS_PERMISSION_GROUPS,
];

pub fn find(code: &str) -> Option<&'static Screen> {
    SCREENS.iter().find(|screen| screen.code == code)
}
