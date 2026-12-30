---
trigger: model_decision
description: Chuẩn cấu trúc thư mục module Angular (URL trùng đường dẫn folder), boundary rules, trách nhiệm từng file, naming và API Angular được dùng. Đọc khi tạo, sửa hoặc review code FE.
---

# Chuẩn cấu trúc FE (Angular, chia theo module)

**Nguyên tắc số 1: nhìn URL là biết file nằm ở đâu.** URL gồm 3 đoạn `/<mảng>/<module>/<màn hình>`, trùng y hệt đường dẫn folder trong `app-core/`:

```text
/finance/expenses/get-list   ->   src/app/app-core/finance/expenses/get-list/
```

Cách chia này do Hy chốt (theo project `webapp-chips-erp`), ưu tiên hơn gợi ý đặt tên trong style guide của Angular. Cú pháp code thì theo [best practices của Angular](https://angular.dev/assets/context/best-practices.md). Rule viết theo Angular 22, lên major mới thì xem lại.

## 1. Cấu trúc thư mục

```text
frontend/
├── e2e/                            # Playwright
└── src/app/
    ├── app.ts / app.config.ts
    ├── app.routes.ts               # app-core (có menu), app-login (không có menu)
    ├── services/                   # Hạ tầng cả app: auth.service.ts, auth-guard.ts, api-interceptor.ts, push.service.ts
    ├── shared/                     # Dùng ở từ 2 module trở lên: i18n/vi.ts, icon/, empty-state/
    ├── app-login/                  # login/, change-password/
    └── app-core/
        ├── app-core.ts / .html     # Khung có menu
        ├── app-core.routes.ts      # Khai báo các mảng
        ├── router.ts               # MENU của app: icon, tên, link, mã quyền. Đọc file này trước để tìm màn hình
        └── finance/                # Mảng
            ├── finance.routes.ts   # Khai báo các module của mảng
            └── expenses/           # Module
                ├── expenses.routes.ts   # Khai báo các màn hình của module
                ├── expenses.type.ts     # interface/type
                ├── expenses.service.ts  # Gọi API
                ├── expenses.store.ts    # Chỉ tạo khi nhiều màn hình cùng dùng 1 state
                ├── get-list/            # Màn hình danh sách
                ├── process/             # Màn hình thêm/sửa
                └── module/              # Phần con của các màn hình
                    ├── get-list-table/
                    └── get-list-detail/
```

- Tên màn hình dùng chung cho mọi module: `get-list` (danh sách), `process` (thêm/sửa), `view` (xem chi tiết), `main` (module không có dạng danh sách). Màn hình đặc biệt thì đặt tên theo việc nó làm.
- **Folder nào ngoài `module/` là màn hình và phải có route cùng tên. Folder nào không có route thì nằm trong `module/`.**
- Đổi tên folder thì đổi luôn `path`, và ngược lại.
- `module/` có phần con thì mới tạo. Tách khi màn hình có nhiều khối độc lập hoặc template dài quá khoảng 150 dòng.
- Không tạo folder theo loại code (`components/`, `hooks/`, `pages/`, `utils/`).
- Không dùng `NgModule`: file `<module>.routes.ts` thay cho `<module>.module.ts` của Angular cũ.

### Các mảng và module của app

| Mảng | Đã có | Tạo khi làm tới |
|---|---|---|
| `overview` | `dashboard` | |
| `farm` | `plots` (đồi, sổ cây), `farm-logs` (nhật ký), `guides` (cẩm nang) | `task-schedules` (lịch việc) |
| `weather` | `forecast` | |
| `labor` | `attendance` (danh sách ngày, không có tiền), `work-orders` (tiền khoán), `staff` (chấm công nhân sự, không có tiền), `salaries` (lương) | |
| `finance` | `expenses` (chi phí), `labor-costs` (nhân công), `capital` (tài chính) | |
| `warehouse` | `stock` (kho) | |
| `incidents` | `reports` (sự cố) | |
| `pests` | `diagnoses` (AI sâu bệnh), `library` (thư viện ảnh, chỉ xem, dùng quyền của `diagnoses`) | |
| `ai` | `assistant` (Nói AI) | |
| `settings` | `menu`, `more` (trang Thêm), `users`, `permission-groups`, `ai-models` | `farm-info`, `audit-logs` |

BE dùng đúng tên mảng và module này. Muốn thêm mảng mới thì hỏi user.

## 2. Boundary rules

Phụ thuộc một chiều: `app-core -> services, shared` và `services -> shared`.

1. Module A không import file của module B, kể cả trong cùng một mảng. Cần dùng chung thì chuyển vào `shared/`; cần sang màn hình của nhau thì điều hướng bằng router.
2. `shared/` không import `services/` hay `app-core/`. `services/` không import `app-core/`.
3. Routes khai báo theo từng cấp: `app-core.routes.ts` -> `<mảng>.routes.ts` -> `<module>.routes.ts` -> màn hình. Không nhảy cấp.
4. Import `shared/`, `services/` bằng alias `~/` (`~/shared/icon/icon`). Import trong cùng module bằng đường dẫn tương đối.

Không tạo `index.ts` gom export (barrel).

## 3. Phân quyền trên FE

- Mỗi module khai báo `data: { screenCode: '<mảng>.<module>' }` và `canActivate: [screenGuard]` trong `<mảng>.routes.ts`. Mã phải có trong `shared/screen-code.ts` và `backend/src/auth/screen.rs`.
- Route thêm/sửa khai báo thêm `data: { action: 'create' }` hoặc `'update'` kèm `screenGuard`.
- Header `x-screen-code` do `api-interceptor.ts` tự gắn theo route đang mở. Không gắn tay.
- Ẩn nút bằng `auth.can('<mã>', 'create')`. Đây chỉ là giao diện, BE mới là nơi chặn thật.
- Module mới thì thêm vào `MENU` trong `router.ts` và tên màn hình vào `VI.screens`. Mảng có từ 2 module thì khai báo `title` cho từng module, app tự hiện thanh chuyển màn hình.
- Mẫu tham khảo: `settings/users/`, `settings/permission-groups/`.

## 4. Trách nhiệm từng phần

| Phần | Nhiệm vụ | Cấm |
|---|---|---|
| Màn hình (`get-list/`, `process/`) | Lấy dữ liệu từ `*.service`/`*.store`, truyền xuống phần con | Inject `HttpClient`, viết URL API |
| Phần con (trong `module/`) | Nhận `input()`, báo lên bằng `output()` | Inject `*.service`, `*.store` |
| `*.service.ts` | URL và request HTTP của module | Giữ state UI, hiện toast |
| `*.store.ts` | State dùng chung giữa nhiều màn hình, bằng `signal`/`computed` | State tạm của 1 component (`isOpen`, `activeTab`) |
| `*.type.ts` | `interface`, `type` khớp với DTO của BE | Logic, tên cột vô nghĩa (`o_1`, `o_2`) |
| `*.routes.ts` | Route, màn hình dùng `loadComponent` | Logic nghiệp vụ |
| `router.ts` | Danh sách menu | Khai báo route |

## 5. Naming

| Loại | File | Class / hằng |
|---|---|---|
| Màn hình | `get-list/get-list.ts` | `GetList`, selector `app-expenses-get-list` |
| Phần con | `module/get-list-table/get-list-table.ts` | `GetListTable`, selector `app-expenses-get-list-table` |
| Gọi API | `expenses.service.ts` | `ExpensesService` |
| Store | `expenses.store.ts` | `ExpensesStore` |
| Type | `expenses.type.ts` | `Expense`, `ExpenseInput` |
| Routes | `expenses.routes.ts` | `expensesRoutes` |
| Pipe / guard | `vnd-pipe.ts` / `auth-guard.ts` | `VndPipe` / `authGuard` |

- File và folder kebab-case. Module số nhiều nếu đếm được.
- **Selector phải có tên module** (`app-<module>-<tên>`), vì nhiều module cùng có `get-list`.
- Chữ tiếng Việt hiện trên giao diện đặt trong `shared/i18n/vi.ts`, không ghi thẳng vào template.
- Màu dùng biến trong `styles.scss` (`var(--color-primary)`), không ghi mã màu trong component. Nút và ô nhập cao theo `var(--control)`: 48px trên điện thoại, máy tính bảng; 40px khi dùng chuột trên máy tính.
- **Vị trí nút theo thói quen đọc (Hy chốt 27/12/2026):** mắt đi từ trái qua phải rồi xuống dưới. Tiêu đề góc trái trên, nút thêm góc phải trên. Lưu, xác nhận, hủy nằm góc phải dưới, thứ tự **Hủy → Lưu**, nút chính ngoài cùng bên phải. Nút mở hộp xóa để bên trái. Đặt nút trong `.actions`, viết đúng thứ tự đó trong HTML.
- **Danh sách làm dạng bảng** (`.table` hoặc `.rows`): một thẻ, hàng tiêu đề cột, dòng mỏng, thẳng cột, nhãn màu. Không xếp mỗi dòng thành một thẻ rời trên máy tính.
- **Mỗi màn hình phải có bố cục riêng cho máy tính, máy tính bảng (từ 48rem) và điện thoại.** Làm máy tính trước, rồi chụp cả 3 cỡ để xem. Thêm màn hình thì thêm đường dẫn vào test tràn ngang trong `e2e/app-core.spec.ts`. Khối dùng chung (`.card`, `.rows`, `.split`, `.segmented`, `.button`...) xem mục 5 của `docx/knowledge/frontend-khung.md`.
- Không đặt tên chung chung: `utils.ts`, `helpers.ts`, `common.ts`.
- Hàm xử lý đặt theo việc nó làm: `saveExpense()`, không phải `onClick()`.

## 6. API Angular

| Dùng | Không dùng |
|---|---|
| Standalone component (mặc định, không ghi `standalone: true`) | `NgModule` |
| OnPush (mặc định từ v22, không cần khai báo) | `ChangeDetectionStrategy.Eager` |
| `input()`, `output()`, `model()` | `@Input()`, `@Output()` |
| `signal()`, `computed()`, `linkedSignal()` | `effect()` để đồng bộ state |
| `inject()` | Inject qua constructor |
| `@Service()` cho singleton | `@Injectable({ providedIn: 'root' })` |
| `@if`, `@for`, `@switch` | `*ngIf`, `*ngFor`, `*ngSwitch` |
| `httpResource()` để đọc | Tự `subscribe` rồi gán vào signal |
| `HttpClient` để ghi (POST/PUT/PATCH/DELETE) | `httpResource()` để ghi, `fetch`, Axios |
| Signal Forms (`@angular/forms/signals`) | Template-driven form |
| `[class.x]`, `[style.x]` | `ngClass`, `ngStyle` |
| `host: {}` trong decorator | `@HostBinding`, `@HostListener` |

- Form lưu bằng `submission(this.serverError, () => this.save())` trong `shared/submission.ts`. Không trả lỗi máy chủ về cho Signal Forms, vì form sẽ không cho bấm Lưu lại.
- Ô tiền và khối lượng dùng `shared/number-input.ts`, hiện số bằng pipe `vnd`, `quantity`.
- Ngày giờ dùng `shared/vn-time.ts` (giờ Việt Nam), nút xóa có hỏi lại dùng `shared/delete-box/`.
- Thành viên chỉ template dùng thì để `protected`; `input`/`output`/`model` để `readonly`.
- TypeScript strict, không dùng `any`.
