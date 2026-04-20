"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import {
  IPC,
  invoke,
  isTauri,
  listen,
  type InferenceDoneEvent,
  type InferenceErrorEvent,
  type InferenceTokenEvent,
} from "@/lib/tauri";

export type InferenceStatus = "idle" | "streaming" | "done" | "error";

export interface InferenceState {
  output: string;
  status: InferenceStatus;
  error: string | null;
  sessionId: string | null;
  tokensPerSecond: number | null;
}

const initialState: InferenceState = {
  output: "",
  status: "idle",
  error: null,
  sessionId: null,
  tokensPerSecond: null,
};

/**
 * React hook that orchestrates a streaming inference round-trip.
 *
 * In a Tauri shell it invokes the Rust `start_inference` command and listens
 * for `inference://token` events. In plain browser mode (e.g. `next dev`)
 * it falls back to a local token simulator so the UI can be iterated on
 * without rebuilding the Rust binary every time.
 */
export function useInference() {
  const [state, setState] = useState<InferenceState>(initialState);
  const unlistenersRef = useRef<Array<() => void>>([]);
  const activeSession = useRef<string | null>(null);
  const startedAt = useRef<number>(0);
  const tokenCount = useRef<number>(0);

  useEffect(() => {
    if (!isTauri()) return;
    let cancelled = false;

    (async () => {
      const offToken = await listen<InferenceTokenEvent>(
        IPC.events.inferenceToken,
        (payload) => {
          if (cancelled) return;
          if (payload.session_id !== activeSession.current) return;
          tokenCount.current += 1;
          const elapsed = (performance.now() - startedAt.current) / 1000;
          setState((s) => ({
            ...s,
            output: s.output + payload.token,
            tokensPerSecond: elapsed > 0 ? tokenCount.current / elapsed : null,
          }));
        },
      );
      const offDone = await listen<InferenceDoneEvent>(
        IPC.events.inferenceDone,
        (payload) => {
          if (cancelled) return;
          if (payload.session_id !== activeSession.current) return;
          setState((s) => ({ ...s, status: "done" }));
        },
      );
      const offErr = await listen<InferenceErrorEvent>(
        IPC.events.inferenceError,
        (payload) => {
          if (cancelled) return;
          if (payload.session_id !== activeSession.current) return;
          setState((s) => ({
            ...s,
            status: "error",
            error: payload.message,
          }));
        },
      );

      unlisteners(offToken, offDone, offErr);
    })();

    return () => {
      cancelled = true;
      unlistenersRef.current.forEach((fn) => fn());
      unlistenersRef.current = [];
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  function unlisteners(...fns: Array<() => void>) {
    unlistenersRef.current.push(...fns);
  }

  const submit = useCallback(async (prompt: string) => {
    const sessionId = crypto.randomUUID();
    activeSession.current = sessionId;
    startedAt.current = performance.now();
    tokenCount.current = 0;
    setState({
      output: "",
      status: "streaming",
      error: null,
      sessionId,
      tokensPerSecond: null,
    });

    if (isTauri()) {
      try {
        await invoke(IPC.commands.startInference, {
          sessionId,
          prompt,
        });
      } catch (e) {
        const message = e instanceof Error ? e.message : String(e);
        setState((s) => ({ ...s, status: "error", error: message }));
      }
      return;
    }

    // --- Browser fallback: local token simulator -------------------------
    await simulateStream(prompt, sessionId, {
      onToken: (tok) => {
        if (activeSession.current !== sessionId) return;
        tokenCount.current += 1;
        const elapsed = (performance.now() - startedAt.current) / 1000;
        setState((s) => ({
          ...s,
          output: s.output + tok,
          tokensPerSecond: elapsed > 0 ? tokenCount.current / elapsed : null,
        }));
      },
      onDone: () => {
        if (activeSession.current !== sessionId) return;
        setState((s) => ({ ...s, status: "done" }));
      },
    });
  }, []);

  const cancel = useCallback(async () => {
    const sid = activeSession.current;
    activeSession.current = null;
    setState((s) => ({ ...s, status: "idle" }));
    if (isTauri() && sid) {
      try {
        await invoke(IPC.commands.cancelInference, { sessionId: sid });
      } catch {
        /* swallow — cancellation is best-effort */
      }
    }
  }, []);

  return { ...state, submit, cancel };
}

// ---------------------------------------------------------------------------
// Browser fallback stream — intentionally dumb, just enough to validate UI.
// Real inference happens in `src-tauri/src/inference/`.
// ---------------------------------------------------------------------------
async function simulateStream(
  prompt: string,
  _sessionId: string,
  handlers: { onToken: (tok: string) => void; onDone: () => void },
) {
  const reply =
    `Echo (browser fallback): "${prompt.trim()}" — ` +
    `this stream is produced in-browser because the Tauri IPC bridge is ` +
    `not attached. Run 'npm run tauri:dev' to get real tokens from the ` +
    `Rust inference engine.`;
  const tokens = reply.match(/\S+\s*|\s+/g) ?? [reply];
  for (const t of tokens) {
    await new Promise((r) => setTimeout(r, 28));
    handlers.onToken(t);
  }
  handlers.onDone();
}
