export interface User {
  id: string;
  phone: string;
  fullName: string;
  isActive: boolean;
  mustChangePassword: boolean;
  groups: string[];
}

export interface CreateUserInput {
  phone: string;
  fullName: string;
  password: string;
}

export interface UpdateUserInput {
  phone: string;
  fullName: string;
  isActive: boolean;
}
