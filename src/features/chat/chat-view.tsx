"use client";

import * as React from "react";
import { ArrowUp, Square, Sparkles } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { Kbd } from "@/components/ui/kbd";
import { cn } from "@/lib/utils";
import { useInference } from "./use-inference";

export function ChatView() {
  const { output, status, error, tokensPerSecond, submit, cancel } =
    useInference();
  const [prompt, setPrompt] = React.useState("");
  const textareaRef = React.useRef<HTMLTextAreaElement>(null);
  const outputRef = React.useRef<HTMLDivElement>(null);

  const isStreaming = status === "streaming";
  const canSubmit = prompt.trim().length > 0 && !isStreaming;

  React.useEffect(() => {
    textareaRef.current?.focus();
  }, []);

  React.useEffect(() => {
    outputRef.current?.scrollTo({
      top: outputRef.current.scrollHeight,
      behavior: "smooth",
    });
  }, [output]);

  async function handleSubmit(e?: React.FormEvent) {
    e?.preventDefault();
    if (!canSubmit) return;
    const p = prompt;
    setPrompt("");
    await submit(p);
  }

  function handleKeyDown(e: React.KeyboardEvent<HTMLTextAreaElement>) {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      handleSubmit();
    }
  }

  return (
    <div className="mx-auto flex h-screen w-full max-w-3xl flex-col px-6 py-10">
      {/* Header */}
      <header className="mb-10 flex items-center justify-between">
        <div className="flex items-center gap-2.5">
          <div className="flex size-7 items-center justify-center rounded-md bg-gradient-to-br from-violet-400/90 to-indigo-500/90 shadow-[0_0_20px_-4px_rgba(139,92,246,0.5)]">
            <Sparkles className="size-4 text-white" strokeWidth={2.5} />
          </div>
          <div className="flex items-baseline gap-2">
            <h1 className="text-sm font-semibold tracking-tight">Komorebi</h1>
            <span className="text-[11px] text-muted-foreground">
              on-device · private
            </span>
          </div>
        </div>
        <div className="flex items-center gap-1.5 text-[11px] text-muted-foreground">
          <StatusDot status={status} />
          <span className="tabular-nums">
            {status === "streaming" && tokensPerSecond
              ? `${tokensPerSecond.toFixed(1)} tok/s`
              : label(status)}
          </span>
        </div>
      </header>

      {/* Output */}
      <div
        ref={outputRef}
        className={cn(
          "min-h-0 flex-1 overflow-y-auto",
          "rounded-xl border border-border/60 bg-card/40 p-6",
          "shadow-[inset_0_1px_0_0_rgba(255,255,255,0.02)]",
        )}
      >
        {output.length === 0 && status === "idle" && <EmptyState />}
        {error && (
          <p className="text-sm text-destructive">
            <span className="font-semibold">Error:</span> {error}
          </p>
        )}
        {output.length > 0 && (
          <div className="whitespace-pre-wrap font-sans text-[15px] leading-7 text-foreground">
            {output}
            {isStreaming && <span className="komorebi-caret" />}
          </div>
        )}
      </div>

      {/* Composer */}
      <form
        onSubmit={handleSubmit}
        className={cn(
          "mt-4 rounded-xl border border-border/60 bg-card/40",
          "transition-colors focus-within:border-ring/60",
        )}
      >
        <Textarea
          ref={textareaRef}
          value={prompt}
          onChange={(e) => setPrompt(e.target.value)}
          onKeyDown={handleKeyDown}
          placeholder="Ask anything — runs locally, never leaves this machine."
          disabled={isStreaming}
          rows={3}
        />
        <div className="flex items-center justify-between border-t border-border/60 px-3 py-2">
          <div className="flex items-center gap-2 text-[11px] text-muted-foreground">
            <Kbd>⏎</Kbd>
            <span>send</span>
            <span className="text-border">·</span>
            <Kbd>⇧⏎</Kbd>
            <span>newline</span>
          </div>
          {isStreaming ? (
            <Button
              type="button"
              size="sm"
              variant="secondary"
              onClick={cancel}
            >
              <Square className="size-3" /> Stop
            </Button>
          ) : (
            <Button type="submit" size="sm" disabled={!canSubmit}>
              Send <ArrowUp className="size-3.5" />
            </Button>
          )}
        </div>
      </form>
    </div>
  );
}

function EmptyState() {
  const examples = [
    "Summarize the architecture of a streaming LLM runtime.",
    "Draft a commit message for a refactor of the inference module.",
    "Explain GGUF quantization levels in two sentences.",
  ];
  return (
    <div className="grid h-full place-items-center">
      <div className="w-full max-w-md text-center">
        <p className="text-sm text-muted-foreground">
          Start a conversation. Everything runs on your machine.
        </p>
        <div className="mt-6 flex flex-col gap-2">
          {examples.map((ex) => (
            <div
              key={ex}
              className="rounded-md border border-border/50 bg-secondary/30 px-3 py-2 text-left text-[13px] text-muted-foreground"
            >
              {ex}
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

function StatusDot({ status }: { status: ReturnType<typeof useInference>["status"] }) {
  const color =
    status === "streaming"
      ? "bg-violet-400"
      : status === "error"
        ? "bg-destructive"
        : status === "done"
          ? "bg-emerald-400"
          : "bg-muted-foreground/60";
  return (
    <span
      className={cn(
        "inline-block size-1.5 rounded-full",
        color,
        status === "streaming" && "animate-pulse",
      )}
    />
  );
}

function label(status: ReturnType<typeof useInference>["status"]) {
  switch (status) {
    case "streaming":
      return "streaming";
    case "done":
      return "ready";
    case "error":
      return "error";
    default:
      return "idle";
  }
}
