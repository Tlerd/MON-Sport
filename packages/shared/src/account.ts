import { z } from 'zod';
import { Phone, PHONE_MESSAGE, Role, Sport, VenueView } from './booking.ts';
import { isWeakPassword } from './common-passwords.ts';
import { OPERATOR_INFO } from './legal/operator.ts';

export const Messages = {
  consent: 'Bạn cần đồng ý với thông báo bảo vệ dữ liệu cá nhân',
  passwordLength: 'Mật khẩu có ít nhất 8 ký tự',
  passwordMax: 'Mật khẩu dài tối đa 128 ký tự',
  name: 'Tên có từ 1 tới 100 ký tự',
  phone: PHONE_MESSAGE,
  hours: 'Giờ đóng cửa phải sau giờ mở cửa',
  grid: 'Giờ phải theo bước 30 phút',
  range: 'Giờ phải trong khoảng 00:00–24:00',
  price: 'Giá phải lớn hơn 0',
  priceMax: 'Giá tối đa 10.000.000đ một giờ',
  invalid: 'Dữ liệu không hợp lệ',
  weakPassword: 'Mật khẩu này quá dễ đoán. Hãy chọn mật khẩu khác',
  tooManyAttempts: 'Bạn đã thử quá nhiều lần. Hãy thử lại sau ít phút',
} as const;

const known = new Set<string>(Object.values(Messages));

export function errorMessage(error: z.ZodError): string {
  const message = error.issues[0]?.message ?? '';
  return known.has(message) ? message : Messages.invalid;
}

export const PRIVACY_NOTICE = [
  `MONSPORT thu thập tên, số điện thoại, trình độ và lịch sử đặt sân của bạn để bạn đặt sân và ghép trận. Bên kiểm soát dữ liệu: ${OPERATOR_INFO.name}.`,
  'Chủ sân của booking và host của trận bạn vào thấy số điện thoại của bạn. Host chấm điểm người chơi sau trận. Host của trận "Host duyệt" thấy điểm uy tín của người xin. Nhân viên của đơn vị thấy tên và số điện thoại của khách đặt sân ở đơn vị đó. Mọi người, kể cả người chưa đăng nhập, thấy tên và trình độ của host trong phòng chờ. Admin của MONSPORT thấy số điện thoại để quản lý tài khoản. MONSPORT không bán dữ liệu của bạn.',
  'Dữ liệu được lưu trên máy chủ Google Cloud tại Singapore. Ứng dụng chưa có chức năng tự xóa tài khoản, nên dữ liệu được lưu cho tới khi có cơ chế xóa hoặc xử lý theo yêu cầu của bạn.',
  'Khi bạn dùng Google, MONSPORT lưu mã tài khoản Google và email đã xác minh. Để xác minh số điện thoại, MONSPORT gửi số của bạn cho nhà cung cấp tin nhắn SMS để gửi mã OTP.',
  'Theo Luật Bảo vệ dữ liệu cá nhân (Luật 91/2025), bạn có quyền xem, sửa, xóa dữ liệu và rút lại sự đồng ý. Hãy gửi yêu cầu qua đầu mối ở trang "Liên hệ và khiếu nại" khi kênh tiếp nhận chính thức mở. Kênh này chưa mở. Từ khi MONSPORT công bố đầu mối, MONSPORT phản hồi lần đầu trong 2 ngày làm việc kể từ khi nhận yêu cầu.',
].join('\n');

export const SkillLevel = z.enum(['BEGINNER', 'INTERMEDIATE', 'ADVANCED']);
export type SkillLevel = z.infer<typeof SkillLevel>;
export const SKILL_LEVEL_LABELS = { BEGINNER: 'Mới chơi', INTERMEDIATE: 'Trung bình', ADVANCED: 'Khá' } as const;
export const SKILL_LEVEL_REQUIRED_MESSAGE = 'Chọn trình độ';

const Name = z.string({ error: Messages.name }).trim().min(1, Messages.name).max(100, Messages.name);
const Password = z.string().min(8, Messages.passwordLength).max(128, Messages.passwordMax);
const Instant = z.iso.datetime({ offset: true });

const notWeak = (data: { phone: unknown; password: unknown }, ctx: z.RefinementCtx) => {
  if (typeof data.password === 'string' && isWeakPassword(data.password, typeof data.phone === 'string' ? data.phone : ''))
    ctx.addIssue({ code: 'custom', path: ['password'], message: Messages.weakPassword });
};

export const RegisterRequest = z
  .object({
    name: Name,
    phone: Phone,
    password: Password,
    skillLevel: SkillLevel.optional(),
    consent: z.literal(true, { error: Messages.consent }),
  })
  .superRefine(notWeak);
export type RegisterRequest = z.infer<typeof RegisterRequest>;

export const ConsentInput = z.object({ consent: z.literal(true, { error: Messages.consent }) });
export type ConsentInput = z.infer<typeof ConsentInput>;

export const CreateOwnerRequest = z.object({ name: Name, phone: Phone, password: Password }).superRefine(notWeak);
export type CreateOwnerRequest = z.infer<typeof CreateOwnerRequest>;

export const CreateStaffRequest = z
  .object({ name: Name, phone: Phone, password: Password, consent: z.literal(true, { error: Messages.consent }) })
  .strict()
  .superRefine(notWeak);
export type CreateStaffRequest = z.infer<typeof CreateStaffRequest>;

export const StaffView = z.object({
  id: z.uuid(),
  name: z.string(),
  phone: Phone,
  venueId: z.uuid(),
  lockedAt: Instant.nullable(),
});
export type StaffView = z.infer<typeof StaffView>;

export const STAFF_PHONE_TAKEN = 'Số này đã có tài khoản';

export const UserSearchRequest = z.object({ phone: Phone });
export type UserSearchRequest = z.infer<typeof UserSearchRequest>;

export const AccountView = z.object({
  id: z.uuid(),
  name: z.string(),
  phone: Phone,
  role: Role,
  lockedAt: Instant.nullable(),
  createdAt: Instant,
});
export type AccountView = z.infer<typeof AccountView>;

const Minutes = (min: number, max: number) => z.int().min(min, Messages.range).max(max, Messages.range).multipleOf(30, Messages.grid);

const VenueFields = z.object({
  ownerId: z.uuid(),
  name: z.string().trim().min(1).max(100),
  address: z.string().trim().min(1).max(200),
  phone: Phone,
  opensAt: Minutes(0, 1410),
  closesAt: Minutes(30, 1440),
});

export const VenueInput = VenueFields.refine((v) => v.closesAt > v.opensAt, { message: Messages.hours, path: ['closesAt'] });
export type VenueInput = z.infer<typeof VenueInput>;

export const VenueUpdate = VenueFields.partial();
export type VenueUpdate = z.infer<typeof VenueUpdate>;

export const PRICE_MAX = 10_000_000;
const Price = z.int().positive(Messages.price).max(PRICE_MAX, Messages.priceMax);

export const CourtInput = z.object({
  name: z.string().trim().min(1).max(50),
  sport: Sport,
  priceNormal: Price,
  pricePeak: Price,
});
export type CourtInput = z.infer<typeof CourtInput>;

export const CourtUpdate = CourtInput.omit({ sport: true }).partial().strict();
export type CourtUpdate = z.infer<typeof CourtUpdate>;

const notEmpty = (body: object) => Object.keys(body).length > 0;

export const OwnerVenueUpdate = VenueFields.pick({ opensAt: true, closesAt: true }).partial().strict().refine(notEmpty, Messages.invalid);
export type OwnerVenueUpdate = z.infer<typeof OwnerVenueUpdate>;

export const OwnerCourtUpdate = CourtInput.pick({ priceNormal: true, pricePeak: true }).partial().strict().refine(notEmpty, Messages.invalid);
export type OwnerCourtUpdate = z.infer<typeof OwnerCourtUpdate>;

export const AdminVenueView = VenueView.extend({
  owner: z.object({ id: z.uuid(), name: z.string(), phone: Phone }),
});
export type AdminVenueView = z.infer<typeof AdminVenueView>;
