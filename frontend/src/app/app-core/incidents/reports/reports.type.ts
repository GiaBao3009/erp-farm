import { ShrunkPhoto } from '~/shared/shrink-photo';

export interface Incident {
  id: string;
  description: string;
  // null là chung cả vườn
  hillName: string | null;
  // Ảnh nhỏ, JPEG dạng base64. null là không có ảnh
  thumbnail: string | null;
  createdByName: string;
  createdAt: string;
  resolvedByName: string | null;
  // null là chưa xử lý
  resolvedAt: string | null;
  resolutionNote: string;
}

export interface IncidentPage {
  items: Incident[];
  hasMore: boolean;
}

export interface PlotOption {
  id: string;
  hillName: string;
}

export interface IncidentInput {
  requestId: string;
  description: string;
  plotId: string | null;
  photo: ShrunkPhoto | null;
}

export interface ResolutionInput {
  isResolved: boolean;
  note: string;
}
