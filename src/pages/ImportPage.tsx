import { useState } from "react";
import { Link } from "react-router-dom";
import { open } from "@tauri-apps/plugin-dialog";
import { api, errMessage } from "../api";
import type { ImportSummary } from "../types";

export function ImportPage() {
  const [path, setPath] = useState("");
  const [sheets, setSheets] = useState<string[]>([]);
  const [sheet, setSheet] = useState("Power Cleaning");
  const [summary, setSummary] = useState<ImportSummary | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function pickFile() {
    setError(null);
    try {
      const selected = await open({
        multiple: false,
        filters: [{ name: "Excel", extensions: ["xlsx", "xls", "xlsm"] }],
      });
      if (!selected || Array.isArray(selected)) return;
      setPath(selected);
      const names = await api.listExcelSheets(selected);
      setSheets(names);
      if (names.includes("Power Cleaning")) {
        setSheet("Power Cleaning");
      } else if (names[0]) {
        setSheet(names[0]);
      }
    } catch (err) {
      setError(errMessage(err));
    }
  }

  async function runImport() {
    if (!path) return;
    setBusy(true);
    setError(null);
    setSummary(null);
    try {
      const res = await api.importExcelSheet(path, sheet || null);
      setSummary(res);
    } catch (err) {
      setError(errMessage(err));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div>
      <div className="page-head">
        <div>
          <h1>Excel import</h1>
          <p>
            Mapper validated against the Power Cleaning sheet: Campaign ← sheet
            name, Lot blocks, tier rows → Article, User/Parola → Account,
            consecutive tiers → Link.
          </p>
        </div>
      </div>

      {error && <div className="error">{error}</div>}

      <div className="panel stack">
        <h2>Workbook</h2>
        <div className="actions">
          <button className="primary" onClick={pickFile} type="button">
            Choose .xlsx
          </button>
        </div>
        <label>
          Path
          <input value={path} readOnly placeholder="No file selected" />
        </label>
        <label>
          Sheet
          <select value={sheet} onChange={(e) => setSheet(e.target.value)}>
            {(sheets.length ? sheets : ["Power Cleaning"]).map((s) => (
              <option key={s} value={s}>
                {s}
              </option>
            ))}
          </select>
        </label>
        <button onClick={runImport} disabled={!path || busy} type="button">
          {busy ? "Importing…" : "Import sheet"}
        </button>
      </div>

      {summary && (
        <div className="success stack" style={{ marginTop: "1rem" }}>
          <div>
            Imported <strong>{summary.campaignName}</strong> —{" "}
            <Link to={`/campaigns/${summary.campaignId}`}>open campaign</Link>
          </div>
          <div>
            Lots {summary.lots} · Articles {summary.articles} · Platforms{" "}
            {summary.platforms} · Accounts {summary.accounts} · Links{" "}
            {summary.links}
          </div>
          {summary.warnings.length > 0 && (
            <ul>
              {summary.warnings.map((w) => (
                <li key={w}>{w}</li>
              ))}
            </ul>
          )}
        </div>
      )}
    </div>
  );
}
