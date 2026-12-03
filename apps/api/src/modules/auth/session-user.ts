import { LEGAL_DOCS_VERSION, type Role, type SessionUser } from '@monsport/shared';

export function toSessionUser(user: { id: string; name: string; role: Role; consentVersion: string | null }): SessionUser {
  return {
    id: user.id,
    name: user.name,
    role: user.role,
    consentRequired: user.role !== 'ADMIN' && user.consentVersion !== LEGAL_DOCS_VERSION,
  };
}
