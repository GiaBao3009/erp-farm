// Lưu một file máy chủ trả về vào máy người dùng
export function saveFile(file: Blob, name: string): void {
  const url = URL.createObjectURL(file);
  const link = document.createElement('a');
  link.href = url;
  link.download = name;
  link.click();
  // Chờ trình duyệt nhận file xong mới bỏ địa chỉ tạm
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}
