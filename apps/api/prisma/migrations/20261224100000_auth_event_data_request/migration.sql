SET LOCAL lock_timeout = '1s';

DO $$
BEGIN
  CREATE TYPE "AuthEventKind" AS ENUM ('LOGIN', 'LOGOUT');
EXCEPTION
  WHEN duplicate_object THEN NULL;
END $$;

CREATE TABLE IF NOT EXISTS "AuthEvent" (
    "id" UUID NOT NULL,
    "userId" UUID NOT NULL,
    "kind" "AuthEventKind" NOT NULL,
    "at" TIMESTAMPTZ(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,
    "ip" TEXT NOT NULL,
    "sourcePort" INTEGER,
    "sessionIssuedAt" TIMESTAMPTZ(3),

    CONSTRAINT "AuthEvent_pkey" PRIMARY KEY ("id"),
    CONSTRAINT "AuthEvent_sourcePort_check" CHECK ("sourcePort" IS NULL OR ("sourcePort" BETWEEN 1 AND 65535))
);

CREATE INDEX IF NOT EXISTS "AuthEvent_userId_at_idx" ON "AuthEvent"("userId", "at");
CREATE INDEX IF NOT EXISTS "AuthEvent_at_idx" ON "AuthEvent"("at");
CREATE INDEX IF NOT EXISTS "AuthEvent_userId_sessionIssuedAt_idx" ON "AuthEvent"("userId", "sessionIssuedAt");

CREATE OR REPLACE FUNCTION auth_event_append_only() RETURNS trigger AS $$
BEGIN
  IF TG_OP = 'UPDATE' THEN
    RAISE EXCEPTION 'AuthEvent is append-only: UPDATE is not allowed';
  END IF;
  IF TG_OP = 'DELETE' AND OLD."at" > now() - interval '12 months' THEN
    RAISE EXCEPTION 'AuthEvent rows younger than 12 months cannot be deleted';
  END IF;
  RETURN OLD;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS "AuthEvent_append_only" ON "AuthEvent";
CREATE TRIGGER "AuthEvent_append_only"
  BEFORE UPDATE OR DELETE ON "AuthEvent"
  FOR EACH ROW
  EXECUTE FUNCTION auth_event_append_only();

CREATE TABLE IF NOT EXISTS "DataRequest" (
    "id" UUID NOT NULL,
    "userId" UUID NOT NULL,
    "requester" TEXT NOT NULL,
    "basis" TEXT NOT NULL,
    "createdAt" TIMESTAMPTZ(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,

    CONSTRAINT "DataRequest_pkey" PRIMARY KEY ("id"),
    CONSTRAINT "DataRequest_requester_check" CHECK (length(btrim("requester")) > 0),
    CONSTRAINT "DataRequest_basis_check" CHECK (length(btrim("basis")) > 0)
);

CREATE INDEX IF NOT EXISTS "DataRequest_userId_createdAt_idx" ON "DataRequest"("userId", "createdAt");

CREATE OR REPLACE FUNCTION data_request_append_only() RETURNS trigger AS $$
BEGIN
  IF TG_OP = 'UPDATE' THEN
    RAISE EXCEPTION 'DataRequest is append-only: UPDATE is not allowed';
  END IF;
  IF TG_OP = 'DELETE' AND OLD."createdAt" > now() - interval '36 months' THEN
    RAISE EXCEPTION 'DataRequest rows younger than 36 months cannot be deleted';
  END IF;
  RETURN OLD;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS "DataRequest_append_only" ON "DataRequest";
CREATE TRIGGER "DataRequest_append_only"
  BEFORE UPDATE OR DELETE ON "DataRequest"
  FOR EACH ROW
  EXECUTE FUNCTION data_request_append_only();

CREATE TABLE IF NOT EXISTS "OAuthRefreshToken" (
    "id" UUID NOT NULL,
    "connectionId" UUID NOT NULL,
    "tokenHash" CHAR(64) NOT NULL,
    "rotatedAt" TIMESTAMPTZ(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,

    CONSTRAINT "OAuthRefreshToken_pkey" PRIMARY KEY ("id"),
    CONSTRAINT "OAuthRefreshToken_connectionId_fkey" FOREIGN KEY ("connectionId") REFERENCES "OAuthConnection"("id") ON DELETE CASCADE ON UPDATE CASCADE
);

CREATE UNIQUE INDEX IF NOT EXISTS "OAuthRefreshToken_tokenHash_key" ON "OAuthRefreshToken"("tokenHash");
CREATE INDEX IF NOT EXISTS "OAuthRefreshToken_connectionId_idx" ON "OAuthRefreshToken"("connectionId");
CREATE INDEX IF NOT EXISTS "OAuthRefreshToken_rotatedAt_idx" ON "OAuthRefreshToken"("rotatedAt");
