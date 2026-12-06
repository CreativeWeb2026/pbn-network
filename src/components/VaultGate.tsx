import { FormEvent, useState } from "react";
import { api, errMessage } from "../api";
import type { VaultStatus } from "../types";

type Props = {
  status: VaultStatus;
  onUnlocked: () => void;
};

export function VaultGate({ status, onUnlocked }: Props) {
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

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
        await api.vaultInitialize(password);
      } else {
        await api.vaultUnlock(password);
      }
      onUnlocked();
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
            required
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
        {error && <div className="error">{error}</div>}
        <button className="primary" type="submit" disabled={busy}>
          {busy ? "…" : status.initialized ? "Unlock" : "Initialize vault"}
        </button>
      </form>
    </div>
  );
}
