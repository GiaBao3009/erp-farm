import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import {
  apply,
  applyEach,
  form,
  FormField,
  FormRoot,
  pattern,
  required,
  validate,
} from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { AddPersonKind } from '~/shared/add-person/add-person-kind';
import { apiErrorMessage } from '~/shared/api-error';
import { DeleteBox } from '~/shared/delete-box/delete-box';
import { DraftStore, TaskDraft } from '~/shared/draft-store';
import { FARM_LOG_KINDS, FarmLogKind, SupplyUse } from '~/shared/farm-work';
import { FieldError } from '~/shared/field-error/field-error';
import { ALL_HILLS, toPlotId } from '~/shared/hill-pipe';
import { VI } from '~/shared/i18n/vi';
import { termDays } from '~/shared/job-term';
import { decimalInputText, MONEY_PATTERN, parseMoney } from '~/shared/number-input';
import { Photo } from '~/shared/photo/photo';
import { PhotoPicker } from '~/shared/photo-picker/photo-picker';
import { jpegUrl, ShrunkPhoto } from '~/shared/shrink-photo';
import { submission } from '~/shared/submission';
import {
  SuppliesForm,
  suppliesSchema,
  SuppliesUsedField,
  toSuppliesUsed,
} from '~/shared/supplies-used/supplies-used';
import { shortDate, vnToday } from '~/shared/vn-time';

import { AttendanceService, taskPhotoUrl } from '../attendance.service';
import {
  AssignmentDetail,
  AttendanceOptions,
  SelectedWorker,
  WorkerOption,
} from '../attendance.type';
import { addByName, WorkerPicker } from '../module/worker-picker/worker-picker';

const LIST_URL = '/labor/attendance/get-list';

interface TaskForm {
  workers: SelectedWorker[];
  taskName: string;
  taskKind: FarmLogKind | '';
  plotId: string;
  startDate: string;
  endDate: string;
  note: string;
  // Vật tư dự kiến, số ngày cách ly không dùng ở đây
  planned: SuppliesForm;
}

@Component({
  imports: [
    AddPersonKind,
    DeleteBox,
    FieldError,
    FormField,
    FormRoot,
    Photo,
    PhotoPicker,
    RouterLink,
    SuppliesUsedField,
    WorkerPicker,
  ],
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
  // Bấm Giao lại trên việc cũ: chép việc, đồi, người, vật tư của việc đó, ngày là hôm nay
  readonly fromId = input<string>();
  // Nói AI điền sẵn
  protected readonly draft = inject(DraftStore).takeTask();

  protected readonly text = VI.attendance;
  protected readonly common = VI.common;
  protected readonly photoText = VI.photo;
  protected readonly aiText = VI.assistant;
  protected readonly allHills = ALL_HILLS;
  protected readonly kinds = FARM_LOG_KINDS;
  protected readonly kindNames = VI.farmLogs.kinds;
  protected readonly options = this.attendanceService.getOptions();
  protected readonly assignment = this.attendanceService.getAssignment(
    () => this.id() ?? this.fromId(),
  );
  private readonly loaded = computed(() =>
    this.assignment.hasValue() ? this.assignment.value() : undefined,
  );
  protected readonly saved = computed(() => (this.id() ? this.loaded() : undefined));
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

  // Tổ trưởng không thấy tiền. Người ghi được Tiền khoán thì nhập luôn lúc giao việc
  protected readonly canSetMoney = computed(() => this.auth.can('labor.work-orders', 'update'));

  protected readonly typedName = signal('');
  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly taskForm = form(
    linkedSignal<TaskForm>(() => {
      const loaded = this.loaded();
      if (loaded)
        return this.id() ? toForm(loaded) : toRepeat(loaded, this.options.value().workers);
      if (this.draft) return fromDraft(this.draft, this.options.value().workers);
      return {
        ...EMPTY_FORM,
        startDate: vnToday(),
        endDate: vnToday(),
        plotId: this.plotOfHill(),
        taskName: this.taskName() ?? '',
        taskKind: FARM_LOG_KINDS.find((kind) => kind === this.taskKind()) ?? '',
      };
    }),
    (path) => {
      apply(path.planned, suppliesSchema);
      applyEach(path.workers, (worker) => {
        pattern(worker.amount, MONEY_PATTERN, { message: VI.common.moneyInvalid });
      });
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

  // Việc đã xong thì kho đã trừ, không sửa vật tư dự kiến nữa
  protected readonly canPlan = computed(
    () => (this.saved()?.status ?? 'in_progress') === 'in_progress',
  );
  protected readonly lastSprays = computed(() => {
    const plotId = this.taskForm.plotId().value();
    const { lastSprays } = this.options.value();
    return plotId === ALL_HILLS
      ? lastSprays
      : lastSprays.filter((spray) => spray.plotId === plotId);
  });

  // "Khoán 3 ngày, quá ngày 01/01 chưa xong là quá hạn."
  protected readonly termHint = computed(() => {
    const { startDate, endDate } = this.taskForm().value();
    if (!startDate || !endDate || endDate < startDate) return VI.attendance.termEmpty;
    return VI.attendance.termHint
      .replace('{days}', String(termDays(startDate, endDate)))
      .replace('{date}', shortDate(endDate));
  });

  // Ảnh kèm theo việc: undefined là giữ ảnh cũ, null là bỏ ảnh
  protected readonly newPhoto = signal<ShrunkPhoto | null | undefined>(undefined);
  protected readonly newPhotoUrl = computed(() => {
    const photo = this.newPhoto();
    return photo ? jpegUrl(photo.thumbnail) : undefined;
  });
  protected readonly savedPhotoUrl = computed(() =>
    this.newPhoto() === undefined ? taskPhotoUrl(this.saved()?.photoId ?? null, true) : null,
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
    // Bước 1: Tên gõ dở chưa bấm Thêm thì thêm luôn
    if (!id) {
      const workers = this.taskForm.workers().value;
      workers.set(addByName(workers(), this.options.value().workers, this.typedName()));
      this.typedName.set('');
    }
    // Bước 2: Sửa việc đang có, hoặc giao việc mới cho cả danh sách
    const { workers, planned, ...value } = this.taskForm().value();
    const newPhoto = this.newPhoto();
    const task = {
      ...value,
      plotId: toPlotId(value.plotId),
      supplies: this.canPlan() ? toSuppliesUsed(planned, false).supplies : undefined,
      photo:
        newPhoto === undefined ? undefined : newPhoto ? { replace: newPhoto } : ('remove' as const),
    };
    if (id) {
      await this.attendanceService.updateAssignment(id, task);
    } else {
      await this.attendanceService.createAssignments({
        ...task,
        workers: workers.map(({ amount, ...worker }) => ({
          ...worker,
          amount: parseMoney(amount) || null,
        })),
      });
    }
    // Bước 3: Về trang Chấm công
    await this.router.navigateByUrl(LIST_URL);
  }
}

const EMPTY_FORM: TaskForm = {
  workers: [],
  taskName: '',
  taskKind: '',
  plotId: '',
  startDate: '',
  endDate: '',
  note: '',
  planned: { supplies: [], quarantineDays: null },
};

function toForm({
  taskName,
  taskKind,
  plotId,
  startDate,
  endDate,
  note,
  supplies,
}: AssignmentDetail): TaskForm {
  const planned = toPlanned(supplies);
  return {
    workers: [],
    taskName,
    taskKind,
    plotId: plotId ?? ALL_HILLS,
    startDate,
    endDate,
    note,
    planned,
  };
}

// Giao lại: giống việc cũ, đủ người làm chung (trừ ai đã ẩn), chỉ khác ngày
function toRepeat(assignment: AssignmentDetail, workers: readonly WorkerOption[]): TaskForm {
  const names = assignment.coworkers
    .filter(({ id }) => workers.some((worker) => worker.id === id))
    .map(({ name }) => name);
  return {
    ...toForm(assignment),
    workers: selectWorkers(names, workers),
    startDate: vnToday(),
    endDate: vnToday(),
  };
}

function fromDraft(draft: TaskDraft, workers: readonly WorkerOption[]): TaskForm {
  const { taskName, taskKind, plotId, startDate, endDate, note } = draft;
  return {
    workers: selectWorkers(draft.workerNames, workers),
    taskName,
    taskKind,
    plotId,
    startDate,
    endDate,
    note,
    planned: toPlanned(draft.supplies),
  };
}

function selectWorkers(
  names: readonly string[],
  workers: readonly WorkerOption[],
): SelectedWorker[] {
  return names.reduce<SelectedWorker[]>((selected, name) => addByName(selected, workers, name), []);
}

function toPlanned(supplies: readonly SupplyUse[]): SuppliesForm {
  return {
    supplies: supplies.map(({ supplyId, quantity }) => ({
      supplyId,
      quantity: decimalInputText(quantity || null),
    })),
    quarantineDays: null,
  };
}
