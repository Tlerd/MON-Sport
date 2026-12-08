use utoipa::OpenApi;

use super::account::{ConsentInput, RegisterRequest, SkillLevel};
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
    ConsentInput
)))]
pub struct ApiDoc;
