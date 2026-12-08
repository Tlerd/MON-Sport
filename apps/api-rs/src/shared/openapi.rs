use utoipa::OpenApi;

use super::availability::{Availability, FreeRange};
use super::booking::{CourtView, Sport, VenueView};

#[derive(OpenApi)]
#[openapi(components(schemas(Sport, CourtView, VenueView, FreeRange, Availability)))]
pub struct ApiDoc;
