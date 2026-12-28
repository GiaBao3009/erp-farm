// Cạnh dài nhất của ảnh gửi đi, đủ để phóng to xem vết bệnh mà không nặng
const PHOTO_SIZE = 1600;
const THUMBNAIL_SIZE = 240;
const QUALITY = 0.8;

export interface ShrunkPhoto {
  // JPEG dạng base64, không có phần đầu "data:image/jpeg;base64,"
  photo: string;
  thumbnail: string;
}

// Thu nhỏ ảnh ngay trên máy cho nhẹ khi sóng yếu. Vẽ lại nên vị trí GPS và tên máy trong ảnh gốc cũng mất.
// File không phải ảnh, hoặc trình duyệt không đọc được loại ảnh đó thì báo lỗi.
export async function shrinkPhoto(file: Blob): Promise<ShrunkPhoto> {
  const image = await createImageBitmap(file);
  try {
    return { photo: toJpeg(image, PHOTO_SIZE), thumbnail: toJpeg(image, THUMBNAIL_SIZE) };
  } finally {
    image.close();
  }
}

// Ảnh nhỏ hiện thẳng trên trang
export function jpegUrl(base64: string): string {
  return `data:image/jpeg;base64,${base64}`;
}

function toJpeg(image: ImageBitmap, size: number): string {
  const scale = Math.min(1, size / Math.max(image.width, image.height));
  const canvas = document.createElement('canvas');
  canvas.width = Math.max(1, Math.round(image.width * scale));
  canvas.height = Math.max(1, Math.round(image.height * scale));
  const context = canvas.getContext('2d');
  if (!context) throw new Error('Không vẽ được ảnh');
  // Ảnh PNG có chỗ trong suốt thì để nền trắng
  context.fillStyle = 'white';
  context.fillRect(0, 0, canvas.width, canvas.height);
  context.drawImage(image, 0, 0, canvas.width, canvas.height);
  return canvas.toDataURL('image/jpeg', QUALITY).split(',')[1];
}
