---
name: test-playwright
description: >-
  Use this skill when writing, running or fixing Playwright end-to-end tests for this project,
  including adding a regression test after a bug fix. Playwright is the mandatory automated
  test gate before a task is considered done.
---

# Test tầng 1: Playwright (bắt buộc)

## Quy ước

- Mọi đường dẫn và lệnh dưới đây tính từ `frontend/`.
- Test đặt trong `e2e/`, mỗi module một file: `e2e/<mang>-<module>.spec.ts`.
- Test chặn bug: `e2e/regression/<yyyy-mm-dd>-<ten-bug>.spec.ts`, đặt tên khớp với file trong `docx/debug/`.
- Chạy 2 project: desktop (1440×900, chính) và mobile (390×844), cấu hình trong `playwright.config.ts`.
- Ưu tiên chọn phần tử bằng `getByRole` / `getByText`. Cần ổn định hơn thì dùng `data-testid`.

## Cài đặt (máy mới)

```bash
npm install
npx playwright install chromium
```

`playwright.config.ts` dùng `webServer` để tự chạy `npm start` và `baseURL: http://localhost:4200`.

## Phạm vi mỗi feature

1. **Render:** các section/field/nút chính hiển thị đúng.
2. **Tương tác:** click, nhập liệu, submit, validation message.
3. **Edge case:** dữ liệu rỗng, lỗi mạng (`page.route` để giả lỗi), sai định dạng.

## Chạy

```bash
npx playwright test                  # toàn bộ
npx playwright test e2e/farm-plots.spec.ts
npx playwright show-report           # xem báo cáo khi fail
```

## Kiểm tra

- Toàn bộ test pass ở máy.
- Test fail thì đọc trace/screenshot trong `test-results/` trước khi sửa. **Không sửa test cho pass nếu chưa chắc là test sai.**
