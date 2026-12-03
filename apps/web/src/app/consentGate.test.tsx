import { LEGAL_DOCS, PRIVACY_NOTICE } from '@monsport/shared';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { createMemoryRouter } from 'react-router';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { App } from './App.tsx';
import { routes } from './router.tsx';

const NOTICE = 'Thông báo bảo vệ dữ liệu cá nhân';
const ok = (body: unknown, status = 200) => Promise.resolve({ ok: true, status, json: () => Promise.resolve(body) });
const user = (role: string, consentRequired: boolean) => ({ id: 'u-1', name: 'An', role, consentRequired });

function stubApi(me: unknown, onConsent?: () => Promise<unknown>) {
  const fetch = vi.fn((url: string) => {
    if (url === '/api/auth/me') return me ? ok(me) : Promise.resolve({ ok: false, status: 401, json: () => Promise.resolve({ message: 'Bạn cần đăng nhập' }) });
    if (url === '/api/auth/consent' && onConsent) return onConsent();
    if (url === '/api/notifications') return ok({ unreadCount: 0, items: [] });
    return ok([]);
  });
  vi.stubGlobal('fetch', fetch);
  return fetch;
}

const consentCalls = (fetch: ReturnType<typeof vi.fn>) => fetch.mock.calls.filter((call) => call[0] === '/api/auth/consent');
const open = (path: string) => render(<App router={createMemoryRouter(routes, { initialEntries: [path] })} />);

describe('Consent gate in the router (F-044)', () => {
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });

  it('AC-9: a user who must consent sees the notice, not the page', async () => {
    stubApi(user('USER', true));
    open('/lich-cua-toi');
    expect(await screen.findByRole('heading', { name: NOTICE })).toBeTruthy();
    for (const paragraph of PRIVACY_NOTICE.split('\n')) expect(screen.getByText(paragraph)).toBeTruthy();
    const gate = within(screen.getByRole('heading', { name: NOTICE }).closest('section')!);
    expect(gate.getByRole('link', { name: LEGAL_DOCS.QUY_CHE.title }).getAttribute('href')).toBe(LEGAL_DOCS.QUY_CHE.path);
    expect(gate.getByRole('link', { name: LEGAL_DOCS.BAO_MAT.title }).getAttribute('href')).toBe(LEGAL_DOCS.BAO_MAT.path);
    expect(LEGAL_DOCS.QUY_CHE.title).toBe('Quy chế hoạt động');
    expect(LEGAL_DOCS.BAO_MAT.title).toBe('Chính sách bảo mật');
    expect((screen.getByRole('checkbox') as HTMLInputElement).checked).toBe(false);
    expect(screen.getByRole('button', { name: 'Đồng ý và tiếp tục' })).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Đăng xuất' })).toBeTruthy();
  });

  it('AC-9: an owner who must consent is gated on an owner route', async () => {
    stubApi(user('OWNER', true));
    open('/chu-san/tong-quan');
    expect(await screen.findByRole('heading', { name: NOTICE })).toBeTruthy();
  });

  it.each(['/san/0199a1b2-0000-7000-8000-000000000001', '/phong-cho', '/doi', '/san', '/ket-noi-ai/cho-phep'])(
    'AC-9: %s shows the notice, not the page',
    async (path) => {
      stubApi(user('USER', true));
      open(path);
      expect(await screen.findByRole('heading', { name: NOTICE })).toBeTruthy();
    },
  );

  it('AC-11: with the box it posts the consent and shows the page that was opened', async () => {
    const accepted = user('USER', false);
    const fetch = stubApi(user('USER', true), () => ok(accepted));
    open('/lich-cua-toi');
    await screen.findByRole('heading', { name: NOTICE });
    fireEvent.click(screen.getByRole('checkbox'));
    fireEvent.click(screen.getByRole('button', { name: 'Đồng ý và tiếp tục' }));
    expect(await screen.findByRole('heading', { level: 1, name: 'Lịch của tôi' })).toBeTruthy();
    expect(screen.queryByRole('heading', { name: NOTICE })).toBeNull();
    const [call] = consentCalls(fetch);
    expect(call?.[1]).toEqual(expect.objectContaining({ method: 'POST' }));
    expect(JSON.parse(call?.[1].body)).toEqual({ consent: true });
  });

  it('AC-11: an API error shows through errorMessage and the gate stays', async () => {
    stubApi(user('USER', true), () => Promise.resolve({ ok: false, status: 500, json: () => Promise.resolve({ message: 'Máy chủ lỗi' }) }));
    open('/ho-so');
    await screen.findByRole('heading', { name: NOTICE });
    fireEvent.click(screen.getByRole('checkbox'));
    fireEvent.click(screen.getByRole('button', { name: 'Đồng ý và tiếp tục' }));
    expect((await screen.findByRole('alert')).textContent).toBe('Máy chủ lỗi');
    expect(screen.getByRole('heading', { name: NOTICE })).toBeTruthy();
  });

  it('AC-12: at 390px the gate has a fitting box and buttons of 44px or more', () => {
    const css = readFileSync(join(import.meta.dirname, './styles.css'), 'utf8');
    expect(css).toMatch(/\.consent-gate \.btn\s*\{[^}]*min-height:\s*44px/);
    expect(css).toMatch(/\.consent-gate\s*\{[^}]*max-width:\s*100%/);
    expect(css).toMatch(/\.consent-gate\s*\{[^}]*overflow-wrap:\s*anywhere/);
  });

  it.each([
    ['/quy-che', LEGAL_DOCS.QUY_CHE.title],
    ['/chinh-sach-bao-mat', LEGAL_DOCS.BAO_MAT.title],
    ['/lien-he', LEGAL_DOCS.LIEN_HE.title],
  ])('AC-13: %s is not blocked', async (path, title) => {
    stubApi(user('USER', true));
    open(path);
    expect(await screen.findByRole('heading', { level: 1, name: title })).toBeTruthy();
    expect(screen.queryByRole('heading', { name: NOTICE })).toBeNull();
  });

  it.each(['/', '/dang-nhap'])('AC-13: %s is not blocked', async (path) => {
    stubApi(user('USER', true));
    open(path);
    expect((await screen.findAllByRole('link', { name: 'Sân' })).length).toBeGreaterThan(0);
    expect(screen.queryByRole('heading', { name: NOTICE })).toBeNull();
  });

  it('AC-13: an admin is never gated', async () => {
    stubApi(user('ADMIN', false));
    open('/admin/tai-khoan');
    expect(await screen.findByRole('heading', { level: 1, name: 'Tài khoản và đơn vị' })).toBeTruthy();
    expect(screen.queryByRole('heading', { name: NOTICE })).toBeNull();
  });
});
