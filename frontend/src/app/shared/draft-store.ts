import { Service, signal } from '@angular/core';

import { FarmLogKind, SupplyUse } from './farm-work';
import { ShrunkPhoto } from './shrink-photo';

// Bản nháp của một việc, chưa lưu
export interface TaskDraft {
  taskName: string;
  taskKind: FarmLogKind | '';
  plotId: string;
  startDate: string;
  endDate: string;
  workerNames: string[];
  note: string;
  supplies: SupplyUse[];
  // AI nghe được gì, để người dùng đối chiếu
  heard: string;
}

// Bản nháp của một sự cố, chưa lưu
export interface IncidentDraft {
  description: string;
  plotId: string;
  photo: ShrunkPhoto | null;
  // AI nghe được gì, để người dùng đối chiếu
  heard: string;
}

// Nói AI điền sẵn rồi mở form của màn hình khác. Form lấy một lần là hết, tải lại trang thì mất
@Service()
export class DraftStore {
  private readonly task = signal<TaskDraft | undefined>(undefined);
  private readonly incident = signal<IncidentDraft | undefined>(undefined);

  putTask(draft: TaskDraft): void {
    this.task.set(draft);
  }

  takeTask(): TaskDraft | undefined {
    const draft = this.task();
    this.task.set(undefined);
    return draft;
  }

  putIncident(draft: IncidentDraft): void {
    this.incident.set(draft);
  }

  takeIncident(): IncidentDraft | undefined {
    const draft = this.incident();
    this.incident.set(undefined);
    return draft;
  }
}
