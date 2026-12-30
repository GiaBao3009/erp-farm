import { skyScene } from './sky';

describe('skyScene', () => {
  it('nắng, mây, mưa theo mã trời', () => {
    expect(skyScene('clearsky_day')).toEqual({
      hasSun: true,
      isNight: false,
      hasCloud: false,
      hasRain: false,
    });
    expect(skyScene('partlycloudy_night')).toMatchObject({
      hasSun: true,
      isNight: true,
      hasCloud: true,
    });
    expect(skyScene('cloudy')).toMatchObject({ hasSun: false, hasCloud: true, hasRain: false });
    expect(skyScene('heavyrainandthunder')).toMatchObject({
      hasSun: false,
      hasCloud: true,
      hasRain: true,
    });
    expect(skyScene('rainshowers_day')).toMatchObject({ hasSun: true, hasRain: true });
  });

  it('chưa có thời tiết thì không vẽ trời gì cả', () => {
    expect(skyScene(undefined)).toMatchObject({ hasSun: false, hasCloud: false, hasRain: false });
  });
});
