import { LEGAL_DOCS, PRIVACY_NOTICE, type SessionUser } from '@monsport/shared';
import { useEffect, useRef, useState } from 'react';
import { api } from '@monsport/client';
import { useAction } from '../../hooks/useAction.ts';

export function ConsentRequired({ onAccepted, onLogout }: { onAccepted: (user: SessionUser) => void; onLogout: () => void }) {
  const [consent, setConsent] = useState(false);
  const { run, busy, error } = useAction();
  const titleRef = useRef<HTMLHeadingElement>(null);

  useEffect(() => {
    titleRef.current?.focus();
  }, []);

  async function accept() {
    if (!consent) return;
    const user = await run(() => api<SessionUser>('/api/auth/consent', { method: 'POST', json: { consent: true } }), 'Không lưu được đồng ý');
    if (user) onAccepted(user);
  }

  return (
    <div className="auth-page">
      <section className="card pad auth-card consent-gate">
        <h1 ref={titleRef} tabIndex={-1} className="consent-gate-title">Thông báo bảo vệ dữ liệu cá nhân</h1>
        <div id="gate-notice" className="privacy">
          {PRIVACY_NOTICE.split('\n').map((paragraph) => <p key={paragraph}>{paragraph}</p>)}
        </div>
        <p className="consent-links">
          Xem{' '}
          <a href={LEGAL_DOCS.QUY_CHE.path} target="_blank" rel="noopener noreferrer" className="link">{LEGAL_DOCS.QUY_CHE.title}</a>
          {' và '}
          <a href={LEGAL_DOCS.BAO_MAT.path} target="_blank" rel="noopener noreferrer" className="link">{LEGAL_DOCS.BAO_MAT.title}</a>
          .
        </p>
        <label className="consent">
          <input type="checkbox" aria-describedby="gate-notice" checked={consent} onChange={(e) => setConsent(e.target.checked)} />
          <span>Tôi đã đọc và đồng ý với thông báo bảo vệ dữ liệu cá nhân ở trên.</span>
        </label>
        {error && <p className="error bad" role="alert">{error}</p>}
        <div className="consent-gate-actions">
          <button type="button" className="btn lime wide" disabled={!consent || busy} onClick={accept}>Đồng ý và tiếp tục</button>
          <button type="button" className="btn ghost wide" disabled={busy} onClick={onLogout}>Đăng xuất</button>
        </div>
      </section>
    </div>
  );
}
