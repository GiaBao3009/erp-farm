---
trigger: model_decision
description: Quy tắc tính toán nghiệp vụ trên FE (phải hỏi user trước), format template Angular và comment UI/flow. Đọc khi viết template, hàm xử lý sự kiện hoặc bất kỳ phép tính nào trên FE.
---

# Clean code FE

## 1. Không đoán mò, không tính bừa

- Không tự bịa công thức, không tự giả định kết quả hay luồng nghiệp vụ.
- Phát sinh nhu cầu tính toán trên FE (điểm, phần trăm, tổng tiền, giảm giá, filter/sort phức tạp...) thì **BẮT BUỘC hỏi user trước**, trình bày:
  1. Đầu vào là gì
  2. Công thức dự kiến
  3. Vì sao tính ở FE mà không phải BE
  4. Chờ user xác nhận rồi mới code
- **Không cần hỏi**: hiển thị nguyên giá trị có sẵn, format hiển thị chuẩn (ví dụ `Intl.NumberFormat('vi-VN')` cho giá VNĐ).

## 2. Format template

- Không viết nhiều thẻ lồng nhau trên cùng 1 dòng.
- Thẻ mở, nội dung, thẻ đóng mỗi thứ một dòng, thụt lề 2 spaces.
- Giữa các khối UI lớn để trống 1 dòng và có comment ngăn cách.
- Template không chứa logic phức tạp: chuyển vào `computed()`.
- `@for` luôn `track` theo id và có `@empty`.

```html
<!-- Bảng danh sách cây trồng -->
<ul class="crop-list">
  @for (crop of crops.value(); track crop.id) {
    <!-- Dòng cây trồng: tên -->
    <li>
      {{ crop.name }}
    </li>
  } @empty {
    <!-- Trạng thái rỗng -->
    <li>
      Chưa có cây trồng nào
    </li>
  }
</ul>
```

## 3. Comment bắt buộc

- **Mỗi khối UI** có comment ngắn phía trên ghi rõ nó là phần UI gì (`<!-- Nút Lưu phiếu nhập -->`).
- **Hàm xử lý sự kiện, `effect()`, hàm trong store** comment theo từng bước:
  1. Validate đầu vào
  2. Gọi api / store
  3. Xử lý thành công (toast, đóng dialog, reset form)
  4. Xử lý lỗi
