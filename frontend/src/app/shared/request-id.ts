// Mã của một lần ghi, gửi lại cùng mã thì BE không tạo thêm bản ghi. Viết kiểu UUID để so được
// với mã BE trả về.
// Không dùng crypto.randomUUID() vì hàm đó không có khi mở app qua http trong mạng nội bộ.
export function createRequestId(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(16));
  const hex = Array.from(bytes, (byte) => byte.toString(16).padStart(2, '0')).join('');
  return hex.replace(/^(.{8})(.{4})(.{4})(.{4})(.{12})$/, '$1-$2-$3-$4-$5');
}
