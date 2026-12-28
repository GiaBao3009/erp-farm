export interface Diagnosis {
  id: string;
  plotName: string | null;
  hillName: string | null;
  note: string;
  // Ảnh nhỏ, JPEG dạng base64
  thumbnail: string;
  createdByName: string;
  createdAt: string;
}

export interface DiagnosisPage {
  items: Diagnosis[];
  hasMore: boolean;
}

export interface PlotOption {
  id: string;
  name: string;
  hillName: string;
}

export interface DiagnosisInput {
  requestId: string;
  plotId: string | null;
  note: string;
  photo: string;
  thumbnail: string;
}
