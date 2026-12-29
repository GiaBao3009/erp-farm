import { Component, computed, inject, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { treeAgeText } from '~/shared/tree-age';
import { shortDate } from '~/shared/vn-time';

import { GuidesService } from '../guides.service';
import { hillGuide, TaskRow } from '../guides.view';
import { AskBox } from '../module/ask-box/ask-box';

const text = VI.guides;

// Cẩm nang: đồi đang ở giai đoạn nào, nên làm việc gì
@Component({
  imports: [AskBox, EmptyState, Icon, RouterLink],
  selector: 'app-guides-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);

  // Đồi đang xem: ?hillId=... Trống thì xem đồi đầu tiên
  readonly hillId = input<string>();
  // Bấm thông báo gợi ý tuần này: ?advice=weekly
  readonly advice = input<string>();

  protected readonly text = text;
  protected readonly common = VI.common;
  protected readonly guide = inject(GuidesService).getGuide();
  protected readonly errorMessage = computed(() => {
    const error = this.guide.error();
    return error ? apiErrorMessage(error) : undefined;
  });
  protected readonly hills = computed(() =>
    this.guide.hasValue() ? this.guide.value().hills : [],
  );
  protected readonly view = computed(() =>
    this.guide.hasValue() ? hillGuide(this.guide.value(), this.hillId()) : undefined,
  );
  protected readonly startedText = computed(() => {
    const startedOn = this.view()?.startedOn;
    return startedOn ? `${text.since} ${shortDate(startedOn)}` : '';
  });
  // "Cây được 2 năm 6 tháng, đang năm thứ 3"
  protected readonly ageText = computed(() => {
    const age = this.view()?.age;
    return age ? `${text.treeAge} ${treeAgeText(age)}, ${text.yearNumber} ${age.yearNumber}` : '';
  });
  // Giai đoạn này từ đâu ra, hoặc cần làm gì để có giai đoạn
  protected readonly stageHint = computed(() => {
    const view = this.view();
    if (view?.isByAge) return text.byAge;
    if (!view?.age) return text.needMonth;
    return view.stage ? '' : text.grownUp;
  });
  protected readonly rows = computed(() =>
    (this.view()?.tasks ?? []).map((task) => ({
      ...task,
      statusText: statusText(task),
      isDone: task.doneCount > 0,
    })),
  );

  protected readonly canAssign = computed(() => this.auth.can('labor.attendance', 'create'));
  protected readonly canCreate = computed(() => this.auth.can('farm.guides', 'create'));
  protected readonly canUpdate = computed(() => this.auth.can('farm.guides', 'update'));
}

function statusText({ isAssigned, doneCount, lastDoneOn }: TaskRow): string {
  if (isAssigned) return text.assigned;
  if (!lastDoneOn) return text.notDone;
  const times = doneCount > 1 ? ` ${doneCount} ${text.times},` : '';
  return `${text.done}${times} ${text.lastOn} ${shortDate(lastDoneOn)}`;
}
