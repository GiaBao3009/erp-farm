import { WritableSignal } from '@angular/core';

import { apiErrorMessage } from './api-error';

// Dùng làm tham số thứ 3 của form(). Lỗi của máy chủ nằm ở signal riêng, không trả về cho form:
// Signal Forms coi lỗi trả về là "form sai" và không cho bấm Lưu lại tới khi người dùng sửa ô nào đó,
// nên mất sóng một lần là không gửi lại được.
export function submission(
  serverError: WritableSignal<string | undefined>,
  save: () => Promise<void>,
) {
  return {
    submission: {
      action: async () => {
        serverError.set(undefined);
        try {
          await save();
        } catch (error) {
          serverError.set(apiErrorMessage(error));
        }
      },
    },
  };
}
