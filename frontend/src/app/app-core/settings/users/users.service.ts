import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { CreateUserInput, UpdateUserInput, User } from './users.type';

const URL = '/api/settings/users';

@Service()
export class UsersService {
  private readonly http = inject(HttpClient);

  // Các hàm get... gọi trong lúc khởi tạo component
  getUsers() {
    return httpResource<User[]>(() => `${URL}?pageSize=100`, { defaultValue: [] });
  }

  getUser(id: () => string | undefined) {
    return httpResource<User>(() => (id() ? `${URL}/${id()}` : undefined));
  }

  createUser(input: CreateUserInput): Promise<User> {
    return firstValueFrom(this.http.post<User>(URL, input));
  }

  updateUser(id: string, input: UpdateUserInput): Promise<User> {
    return firstValueFrom(this.http.put<User>(`${URL}/${id}`, input));
  }

  async resetPassword(id: string, password: string): Promise<void> {
    await firstValueFrom(this.http.post(`${URL}/${id}/reset-password`, { password }));
  }
}
