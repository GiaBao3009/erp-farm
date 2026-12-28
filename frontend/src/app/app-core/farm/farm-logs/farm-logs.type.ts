import { FarmLogKind, SuppliesUsed, SupplyOption } from '~/shared/farm-work';

export interface FarmLog {
  id: string;
  kind: FarmLogKind;
  plotName: string;
  hillName: string;
  doneOn: string;
  // Ngày hết cách ly
  quarantineUntil: string | null;
  isQuarantined: boolean;
  note: string;
  supplies: { name: string; unit: string; quantity: string }[];
  // Tên thợ, chỉ có khi nhật ký tự ghi từ việc khoán
  workers: string[];
  createdByName: string;
  isCancelled: boolean;
}

export interface FarmLogPage {
  items: FarmLog[];
  hasMore: boolean;
}

export interface FarmLogOptions {
  plots: { id: string; name: string; hillName: string }[];
  supplies: SupplyOption[];
}

export interface FarmLogInput extends SuppliesUsed {
  requestId: string;
  kind: FarmLogKind;
  plotId: string;
  doneOn: string;
  note: string;
}
