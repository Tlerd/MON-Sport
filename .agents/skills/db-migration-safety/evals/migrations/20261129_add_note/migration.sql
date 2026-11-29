ALTER TABLE "Booking" ADD COLUMN "note" TEXT NOT NULL DEFAULT '';
UPDATE "Booking" SET "note" = 'legacy' WHERE "createdAt" < '2026-01-01';
ALTER TABLE "Booking" ADD CONSTRAINT "Booking_courtId_fkey" FOREIGN KEY ("courtId") REFERENCES "Court"("id");
ALTER TABLE "Player" RENAME COLUMN "phone" TO "phoneNumber";
