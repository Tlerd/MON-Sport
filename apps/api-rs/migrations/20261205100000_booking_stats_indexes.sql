SET LOCAL lock_timeout = '1s';
SET LOCAL statement_timeout = '5s';
-- Admin stats (StatsService.getStats): Booking by source and createdAt, and by startAt without courtId.
-- Plain CREATE INDEX: Prisma runs this file in a transaction, so CONCURRENTLY cannot run. Booking is small (demo data).
-- migration-check: allow index-existing-table Booking holds only demo data on the live service, so the build takes well under statement_timeout
CREATE INDEX "Booking_source_createdAt_idx" ON "Booking"("source", "createdAt");
CREATE INDEX "Booking_startAt_idx" ON "Booking"("startAt");
