import { Component, computed, inject, input, linkedSignal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { PEST_CODES, PestCode, supplyPhotoUrl } from '~/shared/farm-work';
import { VI } from '~/shared/i18n/vi';
import { Icon, IconName } from '~/shared/icon/icon';
import { Photo } from '~/shared/photo/photo';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { StatCard, StatCards } from '~/shared/stat-cards/stat-cards';
import { VndPipe } from '~/shared/vnd-pipe';

import { StockService } from '../stock.service';
import { StockOverview, Supply, SUPPLY_CATEGORIES, SupplyCategory } from '../stock.type';

type Filter = 'all' | 'low' | SupplyCategory;

// Hình thay ảnh khi vật tư chưa có ảnh
const CATEGORY_ICONS: Record<SupplyCategory, IconName> = {
  fertilizer: 'farm',
  pesticide: 'spray',
  tool: 'tool',
  other: 'stock',
};

// Kho: số còn lại của từng vật tư
@Component({
  imports: [EmptyState, Icon, Photo, QuantityPipe, RouterLink, StatCards, VndPipe],
  selector: 'app-stock-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);

  // ?only=low: bấm Sắp hết hàng ở Tổng quan thì mở sẵn bộ lọc Sắp hết
  readonly only = input<string>();

  protected readonly text = VI.warehouse;
  protected readonly common = VI.common;
  protected readonly filters: readonly { key: Filter; label: string }[] = [
    { key: 'all', label: VI.warehouse.all },
    { key: 'low', label: VI.warehouse.low },
    ...SUPPLY_CATEGORIES.map((key) => ({ key, label: VI.warehouse.categories[key] })),
  ];

  protected readonly stock = inject(StockService).getStock();
  // Đọc value() lúc đang lỗi thì Angular ném lỗi, nên phải hỏi hasValue() trước
  protected readonly data = computed(() =>
    this.stock.hasValue() ? this.stock.value() : undefined,
  );
  protected readonly errorMessage = computed(() => {
    const error = this.stock.error();
    return error ? apiErrorMessage(error) : undefined;
  });
  protected readonly canCreate = computed(() => this.auth.can('warehouse.stock', 'create'));
  protected readonly canUpdate = computed(() => this.auth.can('warehouse.stock', 'update'));

  protected readonly icons = CATEGORY_ICONS;
  protected readonly pestNames = VI.pestNames;
  protected readonly photoUrl = supplyPhotoUrl;

  protected readonly filter = linkedSignal<Filter>(() => (this.only() === 'low' ? 'low' : 'all'));
  // Đổi nhóm vật tư thì bỏ lọc theo sâu bệnh, nhóm thuốc
  protected readonly pest = linkedSignal<Filter, PestCode | undefined>({
    source: this.filter,
    computation: () => undefined,
  });
  protected readonly group = linkedSignal<Filter, string | undefined>({
    source: this.filter,
    computation: () => undefined,
  });
  protected readonly supplies = computed(() => {
    const filter = this.filter();
    const pest = this.pest();
    const group = this.group();
    return (this.data()?.supplies ?? []).filter(
      (supply) =>
        matches(supply, filter) &&
        (!pest || supply.pests.includes(pest)) &&
        (!group || supply.moaGroups.includes(group)),
    );
  });
  // Chỉ hiện loại sâu bệnh, nhóm thuốc đang có trong kho
  protected readonly medicineFilters = computed(() => {
    if (this.filter() !== 'pesticide') return undefined;
    const supplies = this.data()?.supplies ?? [];
    return {
      pests: PEST_CODES.filter((code) => supplies.some(({ pests }) => pests.includes(code))),
      groups: [...new Set(supplies.flatMap(({ moaGroups }) => moaGroups))].sort(),
    };
  });
  protected readonly cards = computed(() => {
    const data = this.data();
    return data ? toCards(data) : [];
  });

  protected pestText(supply: Supply): string {
    return supply.pests.map((code) => VI.pestNames[code].toLowerCase()).join(', ');
  }

  protected isEmpty(supply: Supply): boolean {
    return Number(supply.quantity) === 0;
  }
}

function matches(supply: Supply, filter: Filter): boolean {
  if (filter === 'all') return true;
  return filter === 'low' ? supply.isLow : supply.category === filter;
}

function toCards(data: StockOverview): StatCard[] {
  const text = VI.warehouse.stats;
  const inStock = data.supplies.filter((supply) => Number(supply.quantity) > 0).length;
  // Không được xem tiền thì thẻ đầu là số loại vật tư
  const first: StatCard = data.value
    ? {
        label: text.value,
        value: new VndPipe().transform(data.value.total),
        note:
          data.value.unpricedCount > 0
            ? `${data.value.unpricedCount} ${text.unpriced}`
            : text.valueNote,
        icon: 'stock',
        tone: 'success',
      }
    : {
        label: text.supplies,
        value: data.supplies.length,
        note: `${inStock} ${text.suppliesNote}`,
        icon: 'stock',
        tone: 'success',
      };
  return [
    first,
    {
      label: text.low,
      value: data.supplies.filter((supply) => supply.isLow).length,
      note: text.lowNote,
      icon: 'late',
      tone: 'danger',
    },
    {
      label: text.receipts,
      value: data.receiptsToday,
      note: text.todayNote,
      icon: 'receive',
      tone: 'info',
    },
    {
      label: text.issues,
      value: data.issuesToday,
      note: text.todayNote,
      icon: 'issue',
      tone: 'warning',
    },
  ];
}
