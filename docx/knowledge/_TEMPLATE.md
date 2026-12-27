# <Tên feature / module>

**Liên quan:** `frontend/src/app/app-core/<mang>/<module>/...`, `backend/src/modules/<mang>/<module>/...`, `frontend/e2e/<mang>-<module>.spec.ts`
**Sơ đồ:** [archify/<ten>.html](../archify/<ten>.html)
**Cập nhật:** YYYY-MM-DD

## 1. Mục đích

Feature này giải quyết bài toán gì, cho ai.

## 2. Cấu trúc file

| File | Vai trò |
|---|---|
| `xxx.routes.ts` | |
| `get-list/get-list.ts` | |
| `module/get-list-table/` (phần con, nếu có) | |
| `xxx.store.ts` (nếu có) | |
| `xxx.service.ts` | |

## 3. Luồng hoạt động

**Data flow:** service → store (nếu có) → màn hình → phần con

**UI flow:** người dùng thấy gì, bấm gì, chuyện gì xảy ra

## 4. Lưu ý cho người sau

- Điểm dễ sai, giới hạn hiện tại, hướng mở rộng.
