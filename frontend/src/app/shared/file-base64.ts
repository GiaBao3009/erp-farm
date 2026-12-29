// Đọc file thành base64, không có phần đầu "data:...;base64,"
export function fileBase64(file: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result).split(',')[1] ?? '');
    reader.onerror = () => reject(reader.error ?? new Error('Không đọc được file'));
    reader.readAsDataURL(file);
  });
}
