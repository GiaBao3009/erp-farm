---
name: test-browser-agent
description: >-
  Use this skill for visual, human-like UI verification with a browser agent (Antigravity browser
  subagent, Claude in Chrome / Chrome DevTools MCP, or Playwright MCP) after large UI changes or
  before a demo: checking layout, images, spacing and mobile viewport. Complements, never
  replaces, Playwright tests.
---

# Test tầng 2: Browser agent (kiểm tra trực quan)

## Khi nào chạy

- Đổi UI lớn: thêm hoặc sửa section, đổi layout, đổi theme.
- Trước khi demo hoặc deploy.

## Các bước

1. Chạy dev server trong `frontend/`: `npm start` (http://localhost:4200).
2. Giao cho browser agent (dùng công cụ mà agent hiện tại có):
   - Antigravity: browser subagent
   - Claude Code: Claude in Chrome hoặc Chrome DevTools MCP
   - Codex / khác: Playwright MCP hoặc chụp screenshot bằng Playwright
3. Prompt mẫu cho browser agent:

   > Mở http://localhost:4200 ở viewport 1440×900, rồi lặp lại ở 390×844. Cuộn hết trang và kiểm tra:
   > (1) section nào bị vỡ layout, tràn ngang hoặc chữ đè nhau;
   > (2) ảnh nào không load;
   > (3) nút nào quá nhỏ (< 44px) hoặc bấm không phản hồi;
   > (4) lỗi trong console.
   > Chụp screenshot từng section, liệt kê vấn đề kèm vị trí.

4. Có vấn đề thì sửa xong chạy lại. Lỗi nào có thể tự động hóa thì viết thêm Playwright test.

## Kết quả

- Ghi tóm tắt (pass/vấn đề) vào `docx/handoff.md`.
- Screenshot đáng giữ thì lưu vào `docx/knowledge/assets/`.
- Bước này chạy mỗi lần ra kết quả hơi khác, nên **không dùng làm cổng CI**. Cổng CI là Playwright.
