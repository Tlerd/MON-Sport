import { z } from 'zod';

const FIRST_DATE = '2000-01-01';
const LAST_DATE = '2999-12-31';
const FIRST_INSTANT = Date.parse(`${FIRST_DATE}T00:00:00Z`);
const LAST_INSTANT = Date.parse(`${LAST_DATE}T23:59:59.999Z`);
const OUT_OF_RANGE = 'Ngày ngoài khoảng 2000 đến 2999';

export const DateInput = z.iso.date().refine((date) => date >= FIRST_DATE && date <= LAST_DATE, OUT_OF_RANGE);

export const InstantInput = z.iso.datetime({ offset: true }).refine((value) => {
  const at = Date.parse(value);
  return at >= FIRST_INSTANT && at <= LAST_INSTANT;
}, OUT_OF_RANGE);
