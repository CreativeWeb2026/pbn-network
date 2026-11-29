import { FormEvent, useEffect, useState } from "react";
import { api, errMessage } from "../api";
import type { Account, Platform } from "../types";

export function VaultPage() {
  const [platforms, setPlatforms] = useState<Platform[]>([]);
  const [accounts, setAccounts] = useState<Account[]>([]);
  const [search, setSearch] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [toast, setToast] = useState<string | null>(null);

  const [platformForm, setPlatformForm] = useState({
    name: "",
    baseUrl: "",
    loginUrl: "",
  });
  const [accountForm, setAccountForm] = useState({
    platformId: "",
    username: "",
    email: "",
    password: "",
    notes: "",
  });

  async function refresh(q = search) {
    const [p, a] = await Promise.all([
      api.listPlatforms(),
      api.listAccounts(q || undefined),
    ]);
    setPlatforms(p);
    setAccounts(a);
  }

  useEffect(() => {
    refresh().catch((e) => setError(errMessage(e)));
  }, []);

  async function addPlatform(e: FormEvent) {
    e.preventDefault();
    try {
      await api.createPlatform({
        name: platformForm.name,
        baseUrl: platformForm.baseUrl || undefined,
        loginUrl: platformForm.loginUrl || undefined,
      });
      setPlatformForm({ name: "", baseUrl: "", loginUrl: "" });
      await refresh();
    } catch (err) {
      setError(errMessage(err));
    }
  }

  async function addAccount(e: FormEvent) {
    e.preventDefault();
    try {
      await api.createAccount({
        platformId: Number(accountForm.platformId),
        username: accountForm.username,
        email: accountForm.email || undefined,
        password: accountForm.password || undefined,
        notes: accountForm.notes || undefined,
      });
      setAccountForm({
        platformId: accountForm.platformId,
        username: "",
        email: "",
        password: "",
        notes: "",
      });
      await refresh();
    } catch (err) {
      setError(errMessage(err));
    }
  }

  async function copyUser(account: Account) {
    await navigator.clipboard.writeText(account.username);
    setToast(`Copied username: ${account.username}`);
  }

  async function copyPassword(account: Account) {
    try {
      const pw = await api.revealPassword(account.id);
      await navigator.clipboard.writeText(pw);
      setToast(`Copied password for ${account.username}`);
    } catch (err) {
      setError(errMessage(err));
    }
  }

  return (
    <div>
      <div className="page-head">
        <div>
          <h1>Accounts vault</h1>
          <p>
            Platforms + accounts. Passwords stay encrypted until unlock; copy
            after reveal.
          </p>
        </div>
      </div>

      {error && <div className="error">{error}</div>}
      {toast && <div className="success">{toast}</div>}

      <div className="toolbar">
        <label style={{ minWidth: 260 }}>
          Search
          <input
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") refresh(search);
            }}
            placeholder="user, email, platform…"
          />
        </label>
        <button onClick={() => refresh(search)}>Search</button>
      </div>

      <div className="grid-2">
        <form className="panel stack" onSubmit={addPlatform}>
          <h2>New platform</h2>
          <label>
            Name
            <input
              value={platformForm.name}
              onChange={(e) =>
                setPlatformForm({ ...platformForm, name: e.target.value })
              }
              required
            />
          </label>
          <label>
            Base URL
            <input
              value={platformForm.baseUrl}
              onChange={(e) =>
                setPlatformForm({ ...platformForm, baseUrl: e.target.value })
              }
            />
          </label>
          <label>
            Login URL
            <input
              value={platformForm.loginUrl}
              onChange={(e) =>
                setPlatformForm({ ...platformForm, loginUrl: e.target.value })
              }
            />
          </label>
          <button type="submit">Add platform</button>
        </form>

        <form className="panel stack" onSubmit={addAccount}>
          <h2>New account</h2>
          <label>
            Platform
            <select
              value={accountForm.platformId}
              onChange={(e) =>
                setAccountForm({ ...accountForm, platformId: e.target.value })
              }
              required
            >
              <option value="">Select…</option>
              {platforms.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name}
                </option>
              ))}
            </select>
          </label>
          <label>
            Username
            <input
              value={accountForm.username}
              onChange={(e) =>
                setAccountForm({ ...accountForm, username: e.target.value })
              }
              required
            />
          </label>
          <label>
            Email
            <input
              value={accountForm.email}
              onChange={(e) =>
                setAccountForm({ ...accountForm, email: e.target.value })
              }
            />
          </label>
          <label>
            Password
            <input
              type="password"
              value={accountForm.password}
              onChange={(e) =>
                setAccountForm({ ...accountForm, password: e.target.value })
              }
            />
          </label>
          <label>
            Notes
            <input
              value={accountForm.notes}
              onChange={(e) =>
                setAccountForm({ ...accountForm, notes: e.target.value })
              }
            />
          </label>
          <button className="primary" type="submit">
            Save account
          </button>
        </form>
      </div>

      <div className="table-wrap" style={{ marginTop: "1rem" }}>
        <table>
          <thead>
            <tr>
              <th>Platform</th>
              <th>Username</th>
              <th>Email</th>
              <th>Password</th>
              <th>Notes</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {accounts.map((a) => (
              <tr key={a.id}>
                <td>{a.platformName}</td>
                <td>{a.username}</td>
                <td>{a.email || "—"}</td>
                <td>{a.hasPassword ? "••••••••" : "—"}</td>
                <td>{a.notes || "—"}</td>
                <td className="actions">
                  <button onClick={() => copyUser(a)}>Copy user</button>
                  <button
                    className="primary"
                    disabled={!a.hasPassword}
                    onClick={() => copyPassword(a)}
                  >
                    Copy password
                  </button>
                  <button
                    className="danger"
                    onClick={async () => {
                      await api.deleteAccount(a.id);
                      await refresh();
                    }}
                  >
                    Delete
                  </button>
                </td>
              </tr>
            ))}
            {accounts.length === 0 && (
              <tr>
                <td colSpan={6} className="muted">
                  No accounts yet.
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}
