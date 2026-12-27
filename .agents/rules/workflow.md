---
trigger: model_decision
description: Quy trình AI workflow của dự án gồm tài liệu docx/, test 2 tầng (Playwright + browser agent), debug log, sơ đồ Archify, handoff và checklist trước khi báo xong. Đọc khi viết tài liệu, test, debug, vẽ sơ đồ hoặc kết thúc task.
---

# AI Workflow

## 1. Bản đồ `docx/` (bộ nhớ chung của dev và mọi agent)

```text
docx/
├── README.md        # Mục lục: mỗi file 1 dòng mô tả + KHI NÀO cần đọc
├── handoff.md       # Bàn giao giữa các agent / phiên làm việc
├── knowledge/       # Kiến thức dự án: kiến trúc, nghiệp vụ, feature, ghi chú SDK
├── debug/           # Nhật ký bug: YYYY-MM-DD-ten-bug.md theo template cố định
└── archify/         # Sơ đồ HTML tương tác (+ file .json IR nguồn)
```

Đường dẫn luôn là `docx/` ở **gốc project hiện tại**, không trỏ sang project khác.

## 2. Tài liệu (`docx/knowledge/`)

- Xong một feature/module hoặc thay đổi quan trọng: tạo mới hoặc cập nhật 1 file `.md` theo `docx/knowledge/_TEMPLATE.md`.
- Nội dung bắt buộc: **Mục đích**, **Cấu trúc file**, **Luồng hoạt động (Data Flow & UI Flow)**, **Lưu ý cho người sau**.
- Header bắt buộc có `Liên quan:` (danh sách file code) và `Cập nhật:` (ngày), để biết doc còn khớp với code hay không.
- Thêm/xóa file trong `docx/` thì phải cập nhật `docx/README.md`.

## 3. Test 2 tầng

| Tầng | Công cụ | Vai trò | Khi nào |
|---|---|---|---|
| 1 | **Playwright** (skill `test-playwright`) | Test tự động, ổn định, chạy lại được. **Là cổng bắt buộc** | Mọi feature/sửa đổi; mỗi bug fix có 1 test chặn tái phát |
| 2 | **Browser agent** (skill `test-browser-agent`) | Kiểm tra trực quan như người thật: layout, ảnh, mobile viewport | Khi đổi UI lớn hoặc trước khi demo. Không thay được Playwright |

BE có thêm test API bằng `cargo test` với DB thật, đặt trong `backend/tests/`. Thay đổi chỉ ở BE thì đây là cổng bắt buộc.

Phạm vi Playwright: render UI, tương tác (click, nhập, submit), happy case và edge case (dữ liệu rỗng, lỗi mạng, sai định dạng).

## 4. Debug (`docx/debug/`)

- Dùng skill `debug`. Trước khi sửa, tìm trong `docx/debug/` xem lỗi tương tự đã có chưa.
- Sửa xong ghi 1 file `YYYY-MM-DD-ten-bug.md` theo `docx/debug/_TEMPLATE.md`:
  Triệu chứng → Nguyên nhân gốc → Cách sửa → File liên quan → Test chặn lỗi.

## 5. Sơ đồ (`docx/archify/`)

- Dùng skill `archify`. Xuất HTML tương tác vào `docx/archify/<ten-so-do>.html`.
- Vẽ hoặc cập nhật khi: thêm module mới, đổi luồng dữ liệu, đổi kiến trúc.
- File `.md` trong `knowledge/` phải link tới sơ đồ tương ứng.

## 6. Handoff (`docx/handoff.md`)

Cập nhật **cuối mỗi phiên hoặc mỗi task**: đang làm gì, đã xong gì, việc tiếp theo, vướng mắc, lệnh để chạy lại.

## 7. Checklist trước khi báo hoàn thành

1. **Module:** URL có trùng đường dẫn folder không? Module có độc lập không, có import chéo không?
2. **Dumb UI:** có nhét logic nghiệp vụ hoặc gọi API vào component con không?
3. **Tính toán FE:** đã hỏi và được user xác nhận chưa?
4. **Format & comment:** thẻ có bị dồn dòng không? Đã comment từng khối UI và từng bước flow chưa?
5. **Build:** `npm run build` và `npx ng test --watch=false` (lint nếu có) pass chưa? Sửa BE thì các lệnh ở mục 7 của `be-module-structure.md` pass chưa?
6. **Playwright:** đã viết test và test pass chưa?
7. **Browser agent:** UI đổi lớn thì đã kiểm tra trực quan chưa?
8. **docx:** đã cập nhật `knowledge/`, `README.md`, `debug/` (nếu là bug) chưa?
9. **Archify:** đổi kiến trúc/flow thì đã cập nhật sơ đồ chưa?
10. **Handoff:** đã cập nhật `docx/handoff.md` chưa?
