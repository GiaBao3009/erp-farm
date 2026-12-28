# Nói AI và Model AI

**Liên quan:** `frontend/src/app/app-core/ai/assistant/`, `frontend/src/app/app-core/settings/ai-models/`, `backend/src/modules/ai/assistant/`, `backend/src/modules/settings/ai_models/`, `backend/migrations/20261228180000_create_ai_models.sql`, `frontend/e2e/ai-assistant.spec.ts`, `backend/tests/ai_assistant.rs`
**Cập nhật:** 2026-12-28

## 1. Mục đích

Nói, gõ hoặc chụp hóa đơn, AI điền sẵn form giao việc, sự cố, hóa đơn. Luật ở mục 5 của [logic.md](logic.md): **AI không tự ghi gì.**

## 2. Cấu trúc file

| File | Vai trò |
|---|---|
| FE `ai/assistant/main/` | Màn hình nói, gõ, chụp |
| FE `ai/assistant/recorder.ts`, `wav.ts` | Thu âm, đổi sang WAV nhỏ trước khi gửi |
| FE `ai/assistant/module/bill-form/` | Xem lại từng dòng hóa đơn trước khi lưu |
| FE `shared/draft-store.ts` | Chuyển bản nháp sang form Giao việc, Báo sự cố |
| BE `client.rs` | Gọi Gemini |
| BE `prompt.rs`, `read.rs` | Câu dặn AI, đọc câu trả lời và bỏ phần không hợp lệ |
| BE `service.rs` | `draft` (soạn nháp), `label` (đọc nhãn thuốc), `save_bill` (lưu hóa đơn) |

## 3. Bật AI

1. Hy tạo khóa ở Google AI Studio, nạp tiền qua Google Cloud.
2. Điền `GEMINI_API_KEY` trong `backend/.env`, chạy lại BE. Không ghi khóa vào code, tài liệu hay tin nhắn.
3. Chọn model ở Cài đặt, Model AI. Chưa chọn thì dùng `gemini-3.5-flash-lite`.

## 4. Lưu ý cho người sau

- **Chưa thử với Gemini thật** vì chưa có khóa. Test dùng máy chủ giả.
- Hy muốn dùng 2.5 Flash-Lite. Google chỉ cho dự án đã từng dùng gọi model 2.5, dự án mới phải dùng bản mới hơn (kiểm tra 28/12/2026).
- Gói miễn phí của Google được phép dùng dữ liệu gửi lên để cải thiện sản phẩm. Nạp tiền thì không.
- Micro chỉ chạy khi mở app bằng `https` hoặc `localhost`.
- Người dùng cần quyền `ai.assistant`, cộng với quyền của phần sẽ lưu (Kho, Chi phí, Chấm công, Sự cố).
- Đọc nhãn thuốc nằm ở form vật tư của Kho, dùng quyền của Kho.
