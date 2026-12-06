import { FormEvent, useEffect, useState } from "react";
import { api, errMessage } from "../api";
import type { VaultStatus } from "../types";

type Props = {
  status: VaultStatus;
  onUnlocked: () => void;
};

export function VaultGate({ status, onUnlocked }: Props) {
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [remember, setRemember] = useState(false);
  const [remembered, setRemembered] = useState(status.remembered);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    setRemembered(status.remembered);
  }, [status.remembered]);

  async function submit(e: FormEvent) {
    e.preventDefault();
    setError(null);
    setBusy(true);
    try {
      if (!status.initialized) {
        if (password.length < 8) {
          throw new Error("Master password must be at least 8 characters");
        }
        if (password !== confirm) {
          throw new Error("Passwords do not match");
        }
        await api.vaultInitialize(password, remember);
        setRemembered(remember);
      } else if (!password && remembered) {
        const ok = await api.vaultUnlockRemembered();
        if (!ok) {
          setRemembered(false);
          throw new Error("No saved password on this device");
        }
      } else {
        await api.vaultUnlock(password, remember);
        if (remember) setRemembered(true);
      }
      onUnlocked();
    } catch (err) {
      setError(errMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function unlockWithRemembered() {
    setError(null);
    setBusy(true);
    try {
      const ok = await api.vaultUnlockRemembered();
      if (!ok) {
        setRemembered(false);
        throw new Error("No saved password on this device");
      }
      onUnlocked();
    } catch (err) {
      setRemembered(false);
      setError(errMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function forgetRemembered() {
    setError(null);
    setBusy(true);
    try {
      await api.vaultForgetRemembered();
      setRemembered(false);
      setRemember(false);
    } catch (err) {
      setError(errMessage(err));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="gate">
      <form className="gate-card stack" onSubmit={submit}>
        <div>
          <div className="brand">
            <span className="brand-mark" aria-hidden>
              P
            </span>
            PBN <span>Network</span>
          </div>
          <h1>{status.initialized ? "Unlock vault" : "Create master password"}</h1>
          <p className="muted">
            Local SQLite workspace. Account passwords are encrypted with a key
            derived from your master password.
          </p>
        </div>
        <label>
          Master password
          <input
            type="password"
            autoFocus
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            required={!remembered}
          />
        </label>
        {!status.initialized && (
          <label>
            Confirm password
            <input
              type="password"
              value={confirm}
              onChange={(e) => setConfirm(e.target.value)}
              required
            />
          </label>
        )}
        <label className="checkbox-row">
          <input
            type="checkbox"
            checked={remember}
            onChange={(e) => setRemember(e.target.checked)}
          />
          <span>Remember on this device</span>
        </label>
        <p className="muted gate-hint">
          Optional. Saves the master password in the OS keychain (Windows
          Credential Manager), not in SQLite or the browser. Off by default.
        </p>
        {error && <div className="error">{error}</div>}
        <div className="actions">
          <button className="primary" type="submit" disabled={busy}>
            {busy ? "…" : status.initialized ? "Unlock" : "Initialize vault"}
          </button>
          {status.initialized && remembered && (
            <button type="button" disabled={busy} onClick={unlockWithRemembered}>
              Unlock with saved password
            </button>
          )}
          {remembered && (
            <button type="button" disabled={busy} onClick={forgetRemembered}>
              Forget saved password
            </button>
          )}
        </div>
      </form>
    </div>
  );
}
