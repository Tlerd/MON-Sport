use utoipa::OpenApi;

use super::account::{ConsentInput, RegisterRequest, SkillLevel};
use super::admin_views::{AccountView, AdminStatsView, AdminVenueView, StaffView, VenueStat};
use super::availability::{Availability, FreeRange};
use super::booking::{CourtView, LoginRequest, Role, SessionUser, Sport, VenueView};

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
    AdminStatsView
)))]
pub struct ApiDoc;
