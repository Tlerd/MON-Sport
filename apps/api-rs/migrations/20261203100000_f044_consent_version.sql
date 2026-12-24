SET LOCAL lock_timeout = '1s';
SET LOCAL statement_timeout = '5s';
-- Brief F-044: the LEGAL_DOCS_VERSION that the user agreed to at consentAt. Expand only.
-- No backfill: accounts that agreed before F-043 agreed to a notice without the data controller, so they agree again.
-- AlterTable
ALTER TABLE "User" ADD COLUMN     "consentVersion" VARCHAR(20);
