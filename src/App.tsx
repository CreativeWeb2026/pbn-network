import { useEffect, useState } from "react";
import { BrowserRouter, Navigate, Route, Routes } from "react-router-dom";
import { api, errMessage } from "./api";
import { Layout } from "./components/Layout";
import { VaultGate } from "./components/VaultGate";
import { CampaignDetailPage } from "./pages/CampaignDetailPage";
import { CampaignsPage } from "./pages/CampaignsPage";
import { ImportPage } from "./pages/ImportPage";
import { PostLinkPage } from "./pages/PostLinkPage";
import { VaultPage } from "./pages/VaultPage";
import type { VaultStatus } from "./types";

export default function App() {
  const [status, setStatus] = useState<VaultStatus | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function refreshStatus() {
    const s = await api.vaultStatus();
    setStatus(s);
  }

  useEffect(() => {
    refreshStatus().catch((e) => setError(errMessage(e)));
  }, []);

  if (error) {
    return (
      <div className="gate">
        <div className="gate-card">
          <div className="brand" style={{ marginBottom: "0.75rem" }}>
            <span className="brand-mark" aria-hidden>
              P
            </span>
            PBN <span>Network</span>
          </div>
          <h1>Backend unavailable</h1>
          <p className="muted">
            This UI talks to the Tauri SQLite backend. Run with{" "}
            <code>npm run tauri:dev</code>.
          </p>
          <div className="error">{error}</div>
        </div>
      </div>
    );
  }

  if (!status) {
    return <div className="gate muted">Loading…</div>;
  }

  if (!status.unlocked) {
    return (
      <VaultGate
        status={status}
        onUnlocked={() => {
          refreshStatus().catch((e) => setError(errMessage(e)));
        }}
      />
    );
  }

  return (
    <BrowserRouter>
      <Routes>
        <Route
          element={
            <Layout
              onLock={() => {
                setStatus({ ...status, unlocked: false });
              }}
            />
          }
        >
          <Route index element={<CampaignsPage />} />
          <Route path="campaigns/:id" element={<CampaignDetailPage />} />
          <Route path="vault" element={<VaultPage />} />
          <Route path="post-link" element={<PostLinkPage />} />
          <Route path="import" element={<ImportPage />} />
          <Route path="*" element={<Navigate to="/" replace />} />
        </Route>
      </Routes>
    </BrowserRouter>
  );
}
