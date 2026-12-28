import { encodeWav, toBase64 } from './wav';

const SAMPLE_RATE = 16_000;

// Ghi âm bằng micro của máy. Gemini đọc được WAV, còn mỗi trình duyệt ghi một kiểu file khác nhau
// nên ghi xong thì đổi hết thành WAV 16 kHz một kênh
export class Recorder {
  private constructor(
    private readonly stream: MediaStream,
    private readonly recorder: MediaRecorder,
    private readonly chunks: Blob[],
  ) {}

  // Không có micro, không được phép, hoặc trang không chạy https thì báo lỗi
  static async start(): Promise<Recorder> {
    const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
    const recorder = new MediaRecorder(stream);
    const chunks: Blob[] = [];
    recorder.ondataavailable = ({ data }) => chunks.push(data);
    recorder.start();
    return new Recorder(stream, recorder, chunks);
  }

  // Trả về WAV dạng base64
  async stop(): Promise<string> {
    // Bước 1: Dừng ghi, tắt micro
    await new Promise<void>((resolve) => {
      this.recorder.onstop = () => resolve();
      this.recorder.stop();
    });
    this.release();

    // Bước 2: Giải mã rồi đổi về 16 kHz một kênh
    const file = await new Blob(this.chunks, { type: this.recorder.mimeType }).arrayBuffer();
    const context = new AudioContext();
    const audio = await context.decodeAudioData(file).finally(() => context.close());
    const length = Math.max(1, Math.ceil(audio.duration * SAMPLE_RATE));
    const offline = new OfflineAudioContext(1, length, SAMPLE_RATE);
    const source = offline.createBufferSource();
    source.buffer = audio;
    source.connect(offline.destination);
    source.start();
    const samples = (await offline.startRendering()).getChannelData(0);

    // Bước 3: Đóng thành file WAV
    return toBase64(encodeWav(samples, SAMPLE_RATE));
  }

  // Rời màn hình giữa chừng: tắt micro, bỏ đoạn đang ghi
  release(): void {
    this.stream.getTracks().forEach((track) => track.stop());
  }
}
