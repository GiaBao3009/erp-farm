import { Me } from './auth.type';

// Người dùng mẫu cho unit test.
export const TEST_USER: Me = {
  id: 'user-1',
  phone: '0911111111',
  fullName: 'Tổ trưởng A',
  mustChangePassword: false,
  permissions: { 'farm.plots': { view: true, create: true, update: false, delete: false } },
};
