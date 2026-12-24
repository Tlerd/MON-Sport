pub mod accounts;
pub mod events;
pub mod extract;
pub mod google;
pub mod guard;
pub mod handlers;
pub mod passwords;
pub mod session;
pub mod throttle;

pub use events::{AuthEventKind, record_auth_event, record_logout_if_valid};
pub use extract::{ClientIp, ClientMeta, JsonBody, SentJsonBody};
pub use guard::{
    AdminOnly, AuthUser, OwnerOnly, OwnerOrStaff, OwnerUserStaff, RoleGuard, RolePolicy, UserOnly,
    UserOwnerAdmin, compute_session_user, is_session_revoked,
};
pub use handlers::{consent, login, logout, me, register};
pub use passwords::Passwords;
pub use throttle::{ThrottleCounter, ThrottleService, ip_bucket};
