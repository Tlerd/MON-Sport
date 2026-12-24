CREATE TYPE "AuthEventKind" AS ENUM ('LOGIN', 'LOGOUT');

CREATE TABLE "AuthEvent" (
    "id" UUID NOT NULL,
    "userId" UUID NOT NULL,
    "kind" "AuthEventKind" NOT NULL,
    "at" TIMESTAMPTZ(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,
    "ip" TEXT NOT NULL,
    "sourcePort" INTEGER,

    CONSTRAINT "AuthEvent_pkey" PRIMARY KEY ("id"),
    CONSTRAINT "AuthEvent_sourcePort_check" CHECK ("sourcePort" IS NULL OR ("sourcePort" BETWEEN 1 AND 65535))
);

CREATE INDEX "AuthEvent_userId_at_idx" ON "AuthEvent"("userId", "at");
CREATE INDEX "AuthEvent_at_idx" ON "AuthEvent"("at");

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

CREATE TRIGGER "AuthEvent_append_only"
  BEFORE UPDATE OR DELETE ON "AuthEvent"
  FOR EACH ROW
  EXECUTE FUNCTION auth_event_append_only();

CREATE TABLE "DataRequest" (
    "id" UUID NOT NULL,
    "userId" UUID NOT NULL,
    "requester" TEXT NOT NULL,
    "basis" TEXT NOT NULL,
    "createdAt" TIMESTAMPTZ(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,

    CONSTRAINT "DataRequest_pkey" PRIMARY KEY ("id"),
    CONSTRAINT "DataRequest_requester_check" CHECK (length(btrim("requester")) > 0),
    CONSTRAINT "DataRequest_basis_check" CHECK (length(btrim("basis")) > 0)
);

CREATE INDEX "DataRequest_userId_createdAt_idx" ON "DataRequest"("userId", "createdAt");

CREATE OR REPLACE FUNCTION data_request_append_only() RETURNS trigger AS $$
BEGIN
  RAISE EXCEPTION 'DataRequest is append-only: % is not allowed', TG_OP;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER "DataRequest_append_only"
  BEFORE UPDATE OR DELETE ON "DataRequest"
  FOR EACH ROW
  EXECUTE FUNCTION data_request_append_only();
