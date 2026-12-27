import { addByName } from './worker-picker';

const WORKERS = [{ id: 'worker-1', name: 'Tuấn Bến Tre', currentTask: null }];

describe('addByName', () => {
  it('trùng tên đã có thì dùng lại thợ đó, không tạo người mới', () => {
    const [worker] = addByName([], WORKERS, '  tuấn  bến tre ');
    expect(worker).toMatchObject({ workerId: 'worker-1', workerName: 'Tuấn Bến Tre' });
  });

  it('tên mới thì để BE tạo, thêm hai lần vẫn là một người', () => {
    const once = addByName([], WORKERS, 'An');
    expect(once[0]).toMatchObject({ workerId: null, workerName: 'An' });
    expect(addByName(once, WORKERS, 'AN')).toHaveLength(1);
    expect(addByName(once, WORKERS, '   ')).toHaveLength(1);
  });
});
