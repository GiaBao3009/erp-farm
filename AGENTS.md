# AGENTS.md — Rule chính của dự án (dùng chung cho Antigravity / Claude / Codex)

> File này là **rule cốt lõi, luôn bật**. Chi tiết nằm trong `.agents/rules/` và `.agents/skills/`.
> Nguồn gốc duy nhất của mọi rule/skill là `.agents/`. Không sửa trực tiếp trong `.claude/` hay `.codex/` (đó chỉ là liên kết trỏ về `.agents/`).

## 1. Dự án

- App quản lý vườn sầu riêng cho một vườn duy nhất. Nghiệp vụ, thứ tự làm và những điểm chưa chốt: `docx/knowledge/ke-hoach-san-pham.md`. **Đọc trước khi làm bất kỳ tính năng nào.**
- FE: Angular bản stable mới nhất (hiện là 22) + TypeScript, nằm trong `frontend/`. Nghiệp vụ chia theo module tại `frontend/src/app/app-core/<mang>/<module>/<man-hinh>/`, phần dùng chung ở `frontend/src/app/shared/`.
- BE: Rust (Axum + SQLx), nằm trong `backend/`. Nghiệp vụ chia theo module tại `backend/src/modules/<mang>/<module>/`, trùng tên với FE.
- DB: PostgreSQL. Bảng chỉ được tạo/sửa qua `backend/migrations/`.

## 2. Bắt đầu mỗi phiên làm việc (BẮT BUỘC)

1. Đọc `docx/handoff.md`: đang làm gì, dừng ở đâu, còn vướng gì.
2. Viết code nghiệp vụ thì đọc `docx/knowledge/logic.md`: mọi luật Hy đã chốt. Có dính tới tiền thì đọc thêm `docx/knowledge/finance.md`: mọi cách tính tiền.
   Thiết kế hoặc sửa giao diện thì đọc `docx/knowledge/design.md`. Thiết kế xong thì ghi luật mới vào đó.
3. Đọc `docx/README.md` (mục lục) và **chỉ mở đúng file** liên quan tới task. Không đọc tràn lan cả `docx/`.
4. Trước khi sửa một lỗi, tìm trong `docx/debug/` xem lỗi tương tự đã từng gặp chưa.

### Cách làm việc với Hy (chủ dự án)

1. Làm từng bước nhỏ theo đúng thứ tự trong kế hoạch. Xong mỗi bước thì dừng, nói Hy cần kiểm tra gì và chờ đồng ý rồi mới làm bước sau.
2. Trước mỗi thay đổi lớn, giải thích bằng lời đơn giản: đổi gì, vì sao, ảnh hưởng thế nào.
3. Không tự đoán số liệu còn thiếu. Số chưa kiểm chứng phải ghi rõ là chưa xác nhận.
4. Xong một bước thì đánh dấu vào mục 7 của kế hoạch.

## 3. Rule chi tiết (đọc khi làm việc liên quan)

| Khi nào | Đọc file |
|---|---|
| Tạo, sửa hoặc review code FE | `.agents/rules/fe-module-structure.md` |
| Viết template Angular, comment, có phép tính trên FE | `.agents/rules/fe-clean-code.md` |
| Tạo, sửa hoặc review code BE | `.agents/rules/be-module-structure.md` |
| Tạo/sửa bảng, viết SQL | `.agents/rules/db-schema.md` |
| Viết tài liệu, test, debug, vẽ sơ đồ, kết thúc task | `.agents/rules/workflow.md` |

## 4. Skill có sẵn (`.agents/skills/`)

| Skill | Dùng khi |
|---|---|
| `create-fe-module` | Tạo module hoặc màn hình FE đúng chuẩn folder |
| `create-be-module` | Tạo module BE Rust đúng chuẩn |
| `db-migration` | Tạo/sửa bảng PostgreSQL bằng migration |
| `test-playwright` | Viết và chạy test e2e tự động |
| `test-browser-agent` | Kiểm tra UI trực quan bằng browser agent (desktop và mobile) |
| `debug` | Điều tra và sửa bug, ghi lại vào `docx/debug/` |
| `archify` | Vẽ sơ đồ kiến trúc/flow ra HTML tương tác vào `docx/archify/` |

Agent không tự load skill thì mở `.agents/skills/<ten>/SKILL.md` mà đọc.

## 5. Luật cứng (không có ngoại lệ)

1. **Chia theo module, URL phải trùng đường dẫn folder.** Không import chéo giữa các module. Phần dùng chung phải chuyển vào `frontend/src/app/shared/`.
2. **Không bịa công thức hay phép tính nghiệp vụ, cả FE lẫn BE.** Phải hỏi user trước (nêu đầu vào, công thức, nếu tính ở FE thì nêu lý do).
3. **Không viết dồn nhiều thẻ trên 1 dòng.** Mỗi khối UI đều có comment ghi nó là phần UI gì.
4. **Làm tới đâu viết test tới đó** (FE: Playwright, BE: `cargo test`). Sửa bug nào phải có test chặn bug đó.
5. **Sửa code thì cập nhật `docx/` trong cùng task**, không để "làm sau".
6. **Không sửa migration đã merge hoặc đã chạy ở nơi khác, không tự chạy migration trên production.** Xóa cột/bảng phải hỏi user trước.
7. **Mọi API nghiệp vụ phải có `guard(...)`, mọi module FE phải có `screenCode`.** Không tin `x-screen-code` client gửi lên khi chưa so với danh sách màn hình của API.

## 6. Định nghĩa "XONG" (Definition of Done)

Chỉ được báo hoàn thành khi đủ:

- [ ] Trong `frontend/`: `npm run build` và `npx ng test --watch=false` pass (kèm lint nếu có script)
- [ ] Sửa BE: `cargo fmt --check`, `cargo clippy`, `cargo test`, `cargo sqlx prepare --check` pass (lệnh đầy đủ ở mục 7 của `be-module-structure.md`)
- [ ] Playwright test liên quan pass
- [ ] Đổi UI lớn thì đã chạy skill `test-browser-agent`
- [ ] Đã tạo/cập nhật tài liệu trong `docx/` và cập nhật mục lục `docx/README.md`
- [ ] Đổi kiến trúc hoặc flow thì đã vẽ/cập nhật sơ đồ trong `docx/archify/`
- [ ] Đã cập nhật `docx/handoff.md` cho agent/phiên sau
