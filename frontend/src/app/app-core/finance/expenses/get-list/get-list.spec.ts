import { ComponentFixture, TestBed } from '@angular/core/testing';
import { GetList } from './get-list';

describe('GetList', () => {
  let component: GetList;
  let fixture: ComponentFixture<GetList>;

  beforeEach(async () => {
    await TestBed.configureTestingModule({
      imports: [GetList],
    }).compileComponents();

    fixture = TestBed.createComponent(GetList);
    component = fixture.componentInstance;
    await fixture.whenStable();
  });

  it('should create', () => {
    expect(component).toBeTruthy();
  });
});
