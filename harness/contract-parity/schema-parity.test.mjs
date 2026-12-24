import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join } from 'node:path';
import { expect, test } from 'vitest';
import {
  AccessTokenList,
  AccessTokenScope,
  AccessTokenView,
  AccountView,
  AdminStatsView,
  AdminVenueStat,
  AdminVenueView,
  Availability,
  BookingSource,
  BookingStatus,
  BookingView,
  ConsentInput,
  CourtView,
  CreateAccessTokenResponse,
  FinancialChartPoint,
  FinancialDashboardView,
  FinancialPeriod,
  FreeRange,
  LoginRequest,
  MatchStatus,
  MatchSummary,
  PlayerReputation,
  PlayerRatingView,
  MatchViewerRole,
  MatchView,
  MatchRequestView,
  MatchPlayerView,
  MatchDetailView,
  JoinMode,
  MyBookingView,
  NotificationItemView,
  NotificationReadAllResponse,
  NotificationReadResponse,
  NotificationType,
  NotificationsListResponse,
  OwnerBookingView,
  PaidAtVenueResponse,
  RecurringPhoneBookingResponse,
  RegisterRequest,
  Role,
  SessionUser,
  SkillLevel,
  Sport,
  StaffView,
  VenueView,
} from '../../packages/shared/src/index.ts';

const { z } = createRequire(new URL('../../packages/shared/package.json', import.meta.url))('zod');
const rustSchemas = JSON.parse(readFileSync(join(import.meta.dirname, 'rust-schemas.json'), 'utf8'));

function resolveRef(node, root) {
  if (!node || typeof node !== 'object') return node;
  if (typeof node.$ref === 'string' && node.$ref.startsWith('#/components/schemas/')) {
    const name = node.$ref.slice('#/components/schemas/'.length);
    return resolveRef(root[name], root);
  }
  if (Array.isArray(node.allOf)) {
    const parts = node.allOf.map((part) => resolveRef(part, root));
    return {
      type: 'object',
      properties: Object.assign({}, ...parts.map((part) => part.properties)),
      required: parts.flatMap((part) => part.required ?? []),
    };
  }
  return node;
}

function unwrapNullable(node, root) {
  const resolved = resolveRef(node, root);
  if (!resolved || typeof resolved !== 'object') return { nullable: false, inner: resolved };
  if (Array.isArray(resolved.type) && resolved.type.includes('null')) {
    const types = resolved.type.filter((t) => t !== 'null');
    return { nullable: true, inner: { ...resolved, type: types.length === 1 ? types[0] : types } };
  }
  const branches = resolved.anyOf ?? resolved.oneOf;
  if (Array.isArray(branches)) {
    const nonNull = branches.filter((branch) => branch?.type !== 'null');
    if (nonNull.length < branches.length && nonNull.length === 1) {
      return { nullable: true, inner: resolveRef(nonNull[0], root) };
    }
  }
  if (resolved.nullable === true) {
    return { nullable: true, inner: resolved };
  }
  return { nullable: false, inner: resolved };
}

function compareSchemas(rustNode, zodNode, path) {
  const rust = unwrapNullable(rustNode, rustSchemas);
  const zod = unwrapNullable(zodNode, {});
  expect(rust.nullable, `${path} nullable`).toBe(zod.nullable);

  if (zod.inner.enum) {
    expect([...(rust.inner.enum ?? [])].sort(), `${path} enum`).toEqual([...zod.inner.enum].sort());
  }
  expect(rust.inner.type, `${path} type`).toBe(zod.inner.type);

  if (zod.inner.type === 'object') {
    const rustProps = Object.keys(rust.inner.properties ?? {}).sort();
    const zodProps = Object.keys(zod.inner.properties ?? {}).sort();
    expect(rustProps, `${path} properties`).toEqual(zodProps);
    expect([...(rust.inner.required ?? [])].sort(), `${path} required`).toEqual([...(zod.inner.required ?? [])].sort());
    for (const key of zodProps) {
      compareSchemas(rust.inner.properties[key], zod.inner.properties[key], `${path}.${key}`);
    }
  } else if (zod.inner.type === 'array') {
    compareSchemas(rust.inner.items, zod.inner.items, `${path}[]`);
  }
}

test('Rust utoipa DTO schemas match packages/shared Zod JSON Schemas', () => {
  const sharedSchemas = {
    AccessTokenList,
    AccessTokenScope,
    AccessTokenView,
    AccountView,
    AdminStatsView,
    AdminVenueStat,
    AdminVenueView,
    Availability,
    ConsentInput,
    CourtView,
    CreateAccessTokenResponse,
    FinancialChartPoint,
    FinancialDashboardView,
    FinancialPeriod,
    FreeRange,
    LoginRequest,
    NotificationItemView,
    NotificationReadAllResponse,
    NotificationReadResponse,
    NotificationType,
    NotificationsListResponse,
    RegisterRequest,
    Role,
    SessionUser,
    SkillLevel,
    Sport,
    StaffView,
    VenueView,
    BookingSource,
    BookingStatus,
    BookingView,
    MatchStatus,
    MatchSummary,
    PlayerReputation,
    PlayerRatingView,
    MatchViewerRole,
    MatchView,
    MatchRequestView,
    MatchPlayerView,
    MatchDetailView,
    JoinMode,
    MyBookingView,
    OwnerBookingView,
    PaidAtVenueResponse,
    RecurringPhoneBookingResponse,
  };
  expect(Object.keys(rustSchemas).sort()).toEqual(Object.keys(sharedSchemas).sort());
  for (const [name, zodSchema] of Object.entries(sharedSchemas)) {
    compareSchemas(rustSchemas[name], z.toJSONSchema(zodSchema), name);
  }
});
