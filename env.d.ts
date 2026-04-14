/// <reference types="vite/client" />

interface ImportMetaEnv {
  readonly VITE_TAURI_RELAY_URL?: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}

// global.d.ts 或 index.d.ts 中

interface FilePickerAcceptType {
  description?: string;
  accept: Record<string, string[]>;
}

interface OpenFilePickerOptions {
  multiple?: boolean;
  types?: FilePickerAcceptType[];
  excludeAcceptAllOption?: boolean;
}

interface SaveFilePickerOptions {
  suggestedName?: string;
  types?: FilePickerAcceptType[];
  excludeAcceptAllOption?: boolean;
}

interface FileSystemWritableFileStream extends WritableStream {
  write(data: Blob | BufferSource | string): Promise<void>;
  close(): Promise<void>;
}

interface FileSystemFileHandle {
  kind: 'file';
  name: string;
  getFile(): Promise<File>;
  createWritable(): Promise<FileSystemWritableFileStream>;
}

interface CookieStore {
  get(name: string): Promise<{
    name: string;
    value: string;
    domain: string | null;
    expires: number | null;
    partitioned: boolean;
    path: string;
    sameSite: 'strict' | 'lax' | 'none';
    secure: boolean;
  } | null>;
}

interface Window {
  __TAURI_INTERNALS__?: unknown;
  cookieStore?: CookieStore;
  showOpenFilePicker(options?: OpenFilePickerOptions): Promise<FileSystemFileHandle[]>;
  showSaveFilePicker(options?: SaveFilePickerOptions): Promise<FileSystemFileHandle>;
}
