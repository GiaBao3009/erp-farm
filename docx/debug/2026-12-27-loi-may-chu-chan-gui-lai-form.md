# Mất sóng một lần thì bấm Lưu lại không gửi

**Ngày:** 2026-12-27 · **Mức độ:** nghiêm trọng
**Test chặn lỗi:** `frontend/e2e/labor-work-orders.spec.ts` (mất sóng rồi bấm Lưu lại), `frontend/src/app/shared/api-error.spec.ts`

## Triệu chứng

Lưu lúc mất mạng thì báo lỗi bằng tiếng Anh. Có mạng lại, bấm Lưu tiếp thì không có gì xảy ra. Dính cả 7 form, gồm đăng nhập.

```text
Failed to fetch
```

## Cách tái hiện

1. Mở một form, tắt mạng, bấm Lưu.
2. Bật mạng, bấm Lưu lại mà không sửa ô nào.

## Nguyên nhân gốc

- Form trả lỗi máy chủ về cho Signal Forms (`return { kind: 'server', ... }`). Angular tính lỗi này là lỗi của form tới khi giá trị thay đổi, mà form có lỗi thì `submit()` không chạy action.
- `apiErrorMessage` đọc `error.error.message`. Khi mất mạng, chỗ đó là lỗi của trình duyệt chứ không phải câu của BE.

## Cách sửa

- Thêm `shared/submission.ts`: lỗi máy chủ nằm ở signal `serverError` riêng. Cả 7 form chuyển sang dùng.
- `apiErrorMessage` bỏ qua nội dung lỗi khi `status` là 0.

## File liên quan

- `frontend/src/app/shared/submission.ts`, `frontend/src/app/shared/api-error.ts`

## Bài học / phòng tránh

Form mới luôn dùng `submission(this.serverError, () => this.save())`. Đã ghi vào `fe-module-structure.md`.
