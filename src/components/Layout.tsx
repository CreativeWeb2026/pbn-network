import { NavLink, Outlet } from "react-router-dom";
import { api } from "../api";

type Props = {
  onLock: () => void;
};

export function Layout({ onLock }: Props) {
  return (
    <div className="shell">
      <aside className="sidebar">
        <div className="brand">
          <span className="brand-mark" aria-hidden>
            P
          </span>
          PBN <span>Network</span>
        </div>
        <nav className="nav">
          <NavLink to="/" end>
            Campaigns
          </NavLink>
          <NavLink to="/vault">Accounts vault</NavLink>
          <NavLink to="/post-link">Postează + leagă</NavLink>
          <NavLink to="/import">Excel import</NavLink>
        </nav>
        <div className="sidebar-foot">
          <p className="hint">Local vault · passwords stay on this machine.</p>
          <button
            onClick={async () => {
              await api.vaultLock();
              onLock();
            }}
          >
            Lock vault
          </button>
        </div>
      </aside>
      <main className="main">
        <Outlet />
      </main>
    </div>
  );
}
