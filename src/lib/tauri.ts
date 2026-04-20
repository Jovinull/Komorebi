/**
 * Thin IPC layer. The frontend should only ever talk to the backend through
 * this module — keep command names and event names centralized here so the
 * Rust-side contract has a single source of truth.
 */

export const IPC = {
  commands: {
    startInference: "start_inference",
    cancelInference: "cancel_inference",
    loadModel: "load_model",
    listModels: "list_models",
  },
  events: {
    inferenceToken: "inference://token",
    inferenceDone: "inference://done",
    inferenceError: "inference://error",
  },
} as const;

export type InferenceTokenEvent = {
  session_id: string;
  token: string;
  index: number;
};

export type InferenceDoneEvent = {
  session_id: string;
  total_tokens: number;
  elapsed_ms: number;
};

export type InferenceErrorEvent = {
  session_id: string;
  message: string;
};

/**
 * Detects whether the frontend is running inside the Tauri shell. When served
 * from the browser (plain `next dev`) IPC is unavailable and callers should
 * fall back to a no-op path.
 */
export function isTauri(): boolean {
  if (typeof window === "undefined") return false;
  return (
    "__TAURI_INTERNALS__" in window || "__TAURI_IPC__" in window
  );
}

/** Dynamically import Tauri APIs — avoids breaking SSR/static export. */
export async function invoke<T = unknown>(
  cmd: string,
  args?: Record<string, unknown>,
): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

export async function listen<T>(
  event: string,
  handler: (payload: T) => void,
): Promise<() => void> {
  const { listen } = await import("@tauri-apps/api/event");
  const unlisten = await listen<T>(event, (e) => handler(e.payload));
  return unlisten;
}
