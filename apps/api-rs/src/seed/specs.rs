use crate::shared::account::SkillLevel;
use crate::shared::booking::{BookingStatus, Role, Sport};

pub struct UserSpec {
    pub name: &'static str,
    pub phone: &'static str,
    pub role: Role,
    pub skill_level: Option<SkillLevel>,
}

pub struct VenueSpec {
    pub name: &'static str,
    pub owner_phone: &'static str,
    pub sport: Sport,
    pub price_normal: i32,
    pub price_peak: i32,
}

pub struct PlainBookingSpec {
    pub court: usize,
    pub day: i64,
    pub hour: i64,
    pub hours: i64,
    pub customer: &'static str,
    pub status: BookingStatus,
}

const fn user(
    name: &'static str,
    phone: &'static str,
    role: Role,
    skill_level: Option<SkillLevel>,
) -> UserSpec {
    UserSpec {
        name,
        phone,
        role,
        skill_level,
    }
}

const fn venue(
    name: &'static str,
    owner_phone: &'static str,
    sport: Sport,
    price_normal: i32,
    price_peak: i32,
) -> VenueSpec {
    VenueSpec {
        name,
        owner_phone,
        sport,
        price_normal,
        price_peak,
    }
}

const fn plain(
    court: usize,
    day: i64,
    hour: i64,
    hours: i64,
    customer: &'static str,
    status: BookingStatus,
) -> PlainBookingSpec {
    PlainBookingSpec {
        court,
        day,
        hour,
        hours,
        customer,
        status,
    }
}

pub const BASE_USERS: &[UserSpec] = &[
    user("Admin", "0900000000", Role::Admin, None),
    user("Bình", "0912345678", Role::Owner, None),
    user("Dũng", "0912345679", Role::Owner, None),
    user("Hà", "0912345680", Role::Owner, None),
    user(
        "An",
        "0901234567",
        Role::User,
        Some(SkillLevel::Intermediate),
    ),
    user("Chi", "0901234568", Role::User, Some(SkillLevel::Beginner)),
];

pub const DEMO_USERS: &[UserSpec] = &[
    user(
        "Minh Quân",
        "0901234569",
        Role::User,
        Some(SkillLevel::Advanced),
    ),
    user(
        "Lan Anh",
        "0901234570",
        Role::User,
        Some(SkillLevel::Intermediate),
    ),
    user(
        "Tuấn Kiệt",
        "0901234571",
        Role::User,
        Some(SkillLevel::Beginner),
    ),
    user(
        "Thu Hương",
        "0901234572",
        Role::User,
        Some(SkillLevel::Intermediate),
    ),
    user(
        "Đăng Khoa",
        "0901234573",
        Role::User,
        Some(SkillLevel::Advanced),
    ),
    user(
        "Ngọc Mai",
        "0901234574",
        Role::User,
        Some(SkillLevel::Beginner),
    ),
    user(
        "Hoàng Phúc",
        "0901234575",
        Role::User,
        Some(SkillLevel::Intermediate),
    ),
    user(
        "Bảo Trân",
        "0901234576",
        Role::User,
        Some(SkillLevel::Advanced),
    ),
];

pub const BASE_VENUES: &[VenueSpec] = &[
    venue(
        "Cầu lông A",
        "0912345678",
        Sport::Badminton,
        80_000,
        120_000,
    ),
    venue(
        "Cầu lông B",
        "0912345679",
        Sport::Badminton,
        70_000,
        100_000,
    ),
    venue("Bóng đá A", "0912345680", Sport::Football, 300_000, 500_000),
];

pub const PLAIN_BOOKINGS: &[PlainBookingSpec] = &[
    plain(0, 2, 17, 1, "Chi", BookingStatus::Pending),
    plain(0, 4, 19, 2, "Bảo Trân", BookingStatus::Pending),
    plain(1, 3, 18, 1, "Minh Quân", BookingStatus::Pending),
    plain(2, 3, 10, 1, "An", BookingStatus::Pending),
    plain(3, 5, 19, 1, "Đăng Khoa", BookingStatus::Pending),
    plain(4, 5, 19, 2, "Lan Anh", BookingStatus::Pending),
    plain(5, 6, 20, 1, "Hoàng Phúc", BookingStatus::Pending),
    plain(0, 5, 18, 2, "An", BookingStatus::Confirmed),
    plain(3, 6, 8, 1, "Thu Hương", BookingStatus::Confirmed),
    plain(5, 7, 17, 2, "Minh Quân", BookingStatus::Confirmed),
];
