/// <reference types="vite/client" />

interface ImportMetaEnv {
  readonly VITE_UI_DEMO?: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
