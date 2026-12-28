import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { form, FormField, FormRoot, required, validate } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { DeleteBox } from '~/shared/delete-box/delete-box';
import { FARM_LOG_KINDS } from '~/shared/farm-work';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';

import { AttendanceService } from '../attendance.service';
import { Assignment, AttendanceOptions, CreateInput } from '../attendance.type';
import { addByName, WorkerPicker } from '../module/worker-picker/worker-picker';

const LIST_URL = '/labor/attendance/get-list';

@Component({
  imports: [DeleteBox, FieldError, FormField, FormRoot, RouterLink, WorkerPicker],
  selector: 'app-attendance-process',
  styleUrl: './process.scss',
  templateUrl: './process.html',
})
export class Process {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);
  private readonly attendanceService = inject(AttendanceService);

  // Lấy từ URL: có id là sửa việc của một người, không có là thêm người
  readonly id = input<string>();
  // Giao việc từ bản đồ vườn thì có sẵn đồi: ?hillId=...
  readonly hillId = input<string>();
  // Giao việc từ Cẩm nang thì có sẵn thêm tên và loại việc
  readonly taskName = input<string>();
  readonly taskKind = input<string>();

  protected readonly text = VI.attendance;
  protected readonly common = VI.common;
  protected readonly kinds = FARM_LOG_KINDS;
  protected readonly kindNames = VI.farmLogs.kinds;
  protected readonly options = this.attendanceService.getOptions();
  protected readonly assignment = this.attendanceService.getAssignment(this.id);
  protected readonly saved = computed(() =>
    this.assignment.hasValue() ? this.assignment.value() : undefined,
  );
  protected readonly isPaid = computed(() => this.saved()?.status === 'paid');
  protected readonly isLoading = computed(
    () => this.assignment.isLoading() || this.options.isLoading(),
  );
  protected readonly loadError = computed(() => {
    const error = this.assignment.error() ?? this.options.error();
    return error ? apiErrorMessage(error) : undefined;
  });
  // Đồi chưa canh tác thì không chọn được nữa, trừ khi việc đang sửa đã gắn với nó
  protected readonly plots = computed(() =>
    this.options.value().plots.filter((plot) => plot.isActive || plot.id === this.saved()?.plotId),
  );

  // Bấm Giao việc từ bản đồ thì chọn sẵn đồi đó
  private readonly plotOfHill = computed(
    () => this.plots().find((plot) => plot.hillId === this.hillId())?.id ?? '',
  );

  protected readonly typedName = signal('');
  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly taskForm = form(
    linkedSignal<CreateInput>(() =>
      toForm(this.saved(), {
        plotId: this.plotOfHill(),
        taskName: this.taskName() ?? '',
        taskKind: FARM_LOG_KINDS.find((kind) => kind === this.taskKind()) ?? '',
      }),
    ),
    (path) => {
      validate(path.workers, ({ value }) =>
        this.id() || value().length > 0 || this.typedName().trim()
          ? undefined
          : { kind: 'workers', message: VI.attendance.workerRequired },
      );
      required(path.taskName, { message: VI.common.required });
      required(path.taskKind, { message: VI.common.required });
      required(path.plotId, { message: VI.common.required });
      required(path.startDate, { message: VI.common.required });
      required(path.endDate, { message: VI.common.required });
      validate(path.endDate, ({ value, valueOf }) =>
        value() && value() < valueOf(path.startDate)
          ? { kind: 'endDate', message: VI.attendance.endDateInvalid }
          : undefined,
      );
    },
    submission(this.serverError, () => this.save()),
  );

  protected readonly canDelete = computed(
    () => !!this.id() && !this.isPaid() && this.auth.can('labor.attendance', 'delete'),
  );
  protected readonly deleteError = signal<string | undefined>(undefined);

  protected useRecent(task: AttendanceOptions['tasks'][number]): void {
    this.taskForm.taskName().value.set(task.name);
    this.taskForm.taskKind().value.set(task.kind);
  }

  protected async deleteAssignment(): Promise<void> {
    const id = this.id();
    if (!id) return;
    try {
      await this.attendanceService.deleteAssignment(id);
      await this.router.navigateByUrl(LIST_URL);
    } catch (error) {
      this.deleteError.set(apiErrorMessage(error));
    }
  }

  private async save(): Promise<void> {
    const id = this.id();
    if (id) {
      // Bước 1: Sửa việc của một người
      const { workers: _, ...task } = this.taskForm().value();
      await this.attendanceService.updateAssignment(id, task);
    } else {
      // Bước 1: Tên gõ dở chưa bấm Thêm thì thêm luôn, rồi lưu cả danh sách
      const workers = this.taskForm.workers().value;
      workers.set(addByName(workers(), this.options.value().workers, this.typedName()));
      this.typedName.set('');
      await this.attendanceService.createAssignments(this.taskForm().value());
    }
    // Bước 2: Về danh sách ngày
    await this.router.navigateByUrl(LIST_URL);
  }
}

function toForm(
  saved: Assignment | undefined,
  preset: Pick<CreateInput, 'plotId' | 'taskName' | 'taskKind'>,
): CreateInput {
  const today = vnToday();
  return {
    workers: [],
    taskName: saved?.taskName ?? preset.taskName,
    taskKind: saved?.taskKind ?? preset.taskKind,
    plotId: saved?.plotId ?? preset.plotId,
    startDate: saved?.startDate ?? today,
    endDate: saved?.endDate ?? today,
    note: saved?.note ?? '',
  };
}
