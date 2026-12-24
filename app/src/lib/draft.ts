import { useCallback, useEffect, useRef, useState } from "react";

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

/**
 * Sends values one after the other, at most one every `ms`. A newer value replaces one of the same
 * `keyOf` that still waits, so the last one always arrives. `onIdle` runs when nothing is left.
 */
export function createSender<T>(
  send: (value: T) => Promise<unknown>,
  { ms, keyOf, onIdle }: { ms: number; keyOf: (value: T) => unknown; onIdle: () => void },
) {
  const waiting = new Map<unknown, T>();
  let busy = false;
  const run = async () => {
    if (busy) return;
    busy = true;
    for (let next = waiting.entries().next(); !next.done; next = waiting.entries().next()) {
      const [key, value] = next.value;
      waiting.delete(key);
      // A failed send was reported by the mutation; the next value may work.
      await Promise.all([send(value).catch(() => {}), wait(ms)]);
    }
    busy = false;
    onIdle();
  };
  return (value: T) => {
    waiting.set(keyOf(value), value);
    void run();
  };
}

const same = () => 0;

/**
 * A value while it is dragged: shown at once and sent by [`createSender`]. Until everything is sent
 * after the release (`commit`), the draft hides older states read meanwhile.
 */
export function useDraft<T>(
  value: T,
  send: (value: T) => Promise<unknown>,
  { ms = 80, keyOf = same }: { ms?: number; keyOf?: (value: T) => unknown } = {},
) {
  const [draft, setDraft] = useState<{ value: T } | null>(null);
  const held = useRef(false);
  const latest = useRef({ send, keyOf });
  useEffect(() => {
    latest.current = { send, keyOf };
  });
  const [push] = useState(() =>
    createSender<T>((v) => latest.current.send(v), {
      ms,
      keyOf: (v) => latest.current.keyOf(v),
      onIdle: () => !held.current && setDraft(null),
    }),
  );
  const show = useCallback(
    (v: T, hold: boolean) => {
      held.current = hold;
      setDraft({ value: v });
      push(v);
    },
    [push],
  );
  const change = useCallback((v: T) => show(v, true), [show]);
  const commit = useCallback((v: T) => show(v, false), [show]);
  return { value: draft ? draft.value : value, change, commit };
}
