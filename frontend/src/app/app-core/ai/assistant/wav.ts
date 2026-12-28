const HEADER_SIZE = 44;
const BYTES_PER_SAMPLE = 2;

// Đóng các mẫu âm thanh (-1 tới 1) thành file WAV 16 bit một kênh
export function encodeWav(samples: Float32Array, sampleRate: number): Uint8Array {
  const dataSize = samples.length * BYTES_PER_SAMPLE;
  const bytes = new Uint8Array(HEADER_SIZE + dataSize);
  const view = new DataView(bytes.buffer);
  const writeText = (offset: number, text: string) =>
    bytes.set(new TextEncoder().encode(text), offset);

  // Phần đầu file theo chuẩn RIFF/WAVE, số viết theo kiểu byte nhỏ đứng trước
  writeText(0, 'RIFF');
  view.setUint32(4, HEADER_SIZE - 8 + dataSize, true);
  writeText(8, 'WAVEfmt ');
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true);
  view.setUint16(22, 1, true);
  view.setUint32(24, sampleRate, true);
  view.setUint32(28, sampleRate * BYTES_PER_SAMPLE, true);
  view.setUint16(32, BYTES_PER_SAMPLE, true);
  view.setUint16(34, 8 * BYTES_PER_SAMPLE, true);
  writeText(36, 'data');
  view.setUint32(40, dataSize, true);

  samples.forEach((sample, index) => {
    const value = Math.max(-1, Math.min(1, sample));
    view.setInt16(HEADER_SIZE + index * BYTES_PER_SAMPLE, Math.round(value * 0x7fff), true);
  });
  return bytes;
}

export function toBase64(bytes: Uint8Array): string {
  // Đổi từng khúc: đưa cả triệu byte vào một lần gọi hàm thì trình duyệt báo tràn
  const chunkSize = 0x8000;
  let text = '';
  for (let start = 0; start < bytes.length; start += chunkSize) {
    text += String.fromCharCode(...bytes.subarray(start, start + chunkSize));
  }
  return btoa(text);
}
