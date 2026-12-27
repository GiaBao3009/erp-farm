import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import {
  PermissionGroup,
  PermissionGroupInput,
  PermissionGroupSummary,
  PermissionScreen,
  UserOption,
} from './permission-groups.type';

const URL = '/api/settings/permission-groups';

@Service()
export class PermissionGroupsService {
  private readonly http = inject(HttpClient);

  // Các hàm get... gọi trong lúc khởi tạo component
  getGroups() {
    return httpResource<PermissionGroupSummary[]>(() => `${URL}?pageSize=100`, {
      defaultValue: [],
    });
  }

  getGroup(id: () => string | undefined) {
    return httpResource<PermissionGroup>(() => (id() ? `${URL}/${id()}` : undefined));
  }

  getScreens() {
    return httpResource<PermissionScreen[]>(() => `${URL}/screens`, { defaultValue: [] });
  }

  getUserOptions() {
    return httpResource<UserOption[]>(() => '/api/settings/users?pageSize=100', {
      defaultValue: [],
    });
  }

  createGroup(group: PermissionGroupInput): Promise<PermissionGroup> {
    return firstValueFrom(this.http.post<PermissionGroup>(URL, group));
  }

  updateGroup(id: string, group: PermissionGroupInput): Promise<PermissionGroup> {
    return firstValueFrom(this.http.put<PermissionGroup>(`${URL}/${id}`, group));
  }

  async deleteGroup(id: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/${id}`));
  }
}
