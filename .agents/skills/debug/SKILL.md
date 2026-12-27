---
name: debug
description: >-
  Use this skill when investigating or fixing a bug, error, failing test or unexpected UI
  behavior in this project. Enforces checking past bugs in docx/debug/ first, finding the
  root cause before fixing, adding a regression test, and logging the bug afterwards.
---

# Debug

## Quy trình

1. **Tra lịch sử:** tìm trong `docx/debug/` theo từ khóa của lỗi (thông báo lỗi, tên component).
   `Select-String -Path docx/debug/*.md -Pattern "<tu-khoa>"`
   Lỗi đã từng gặp thì áp dụng lại cách sửa cũ và kiểm tra vì sao nó tái phát.
2. **Tái hiện:** viết các bước tái hiện, tốt nhất là một test đang fail (FE: Playwright, BE: `cargo test`).
3. **Tìm nguyên nhân gốc:** đọc log/console/network, thu hẹp phạm vi. **Không sửa khi chưa chỉ ra được nguyên nhân.**
   Không đoán nghiệp vụ. Nếu nguyên nhân liên quan đến công thức/luồng nghiệp vụ chưa rõ thì hỏi user.
4. **Sửa tối thiểu:** chỉ sửa đúng chỗ gây lỗi, không refactor lan rộng trong cùng lần sửa.
5. **Chặn tái phát:** test ở bước 2 phải chuyển sang pass, lưu vào `frontend/e2e/regression/` hoặc `backend/tests/`.
6. **Ghi nhật ký:** tạo `docx/debug/YYYY-MM-DD-ten-bug.md` theo `docx/debug/_TEMPLATE.md` và thêm vào mục lục `docx/README.md`.

## Kiểm tra

- Test regression pass, toàn bộ Playwright test pass, `npm run build` pass. Sửa BE thì `cargo test` pass.
