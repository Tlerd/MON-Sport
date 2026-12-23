use utoipa::OpenApi;

use super::access_token::{
    AccessTokenList, AccessTokenScope, AccessTokenView, CreateAccessTokenResponse,
};
use super::account::{ConsentInput, RegisterRequest, SkillLevel};
use super::admin_views::{AccountView, AdminStatsView, AdminVenueView, StaffView, VenueStat};
use super::availability::{Availability, FreeRange};
use super::booking::{
    BookingSource, BookingStatus, CourtView, LoginRequest, Role, SessionUser, Sport, VenueView,
};
use super::booking_views::{
    BookingView, MatchStatus, MatchSummary, MyBookingView, OwnerBookingView, PaidAtVenueResponse,
    RecurringPhoneBookingResponse,
};
use super::finance::{FinancialChartPoint, FinancialDashboardView, FinancialPeriod};
use super::notification::{
    NotificationItemView, NotificationReadAllResponse, NotificationReadResponse, NotificationType,
    NotificationsListResponse,
};

#[derive(OpenApi)]
#[openapi(components(schemas(
    Sport,
    CourtView,
    VenueView,
    FreeRange,
    Availability,
    Role,
    SkillLevel,
    SessionUser,
    LoginRequest,
    RegisterRequest,
    ConsentInput,
    StaffView,
    AccountView,
    AdminVenueView,
    VenueStat,
    AdminStatsView,
    AccessTokenScope,
    AccessTokenView,
    CreateAccessTokenResponse,
    AccessTokenList,
    NotificationType,
    NotificationItemView,
    NotificationsListResponse,
    NotificationReadResponse,
    NotificationReadAllResponse,
    FinancialPeriod,
    FinancialChartPoint,
    FinancialDashboardView,
    BookingStatus,
    BookingSource,
    MatchStatus,
    MatchSummary,
    BookingView,
    MyBookingView,
    OwnerBookingView,
    PaidAtVenueResponse,
    RecurringPhoneBookingResponse
)))]
pub struct ApiDoc;
