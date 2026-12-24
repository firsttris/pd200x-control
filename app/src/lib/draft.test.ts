import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useDraft } from "./draft";

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

const later = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));

describe("useDraft", () => {
  it("sends a drag of 120 moves a dozen times a second and the last value always", async () => {
    const sent: number[] = [];
    const { result } = renderHook(() => useDraft<number>(0, async (v: number) => sent.push(v)));
    for (let i = 1; i <= 120; i++) {
      act(() => result.current.change(i));
      await later(8);
    }
    act(() => result.current.commit(120));
    await later(200);
    expect(sent.length).toBeLessThanOrEqual(14);
    expect(sent.at(-1)).toBe(120);
  });

  it("waits for a slow microphone instead of queueing up", async () => {
    let running = 0;
    let most = 0;
    const sent: number[] = [];
    const slow = async (v: number) => {
      most = Math.max(most, ++running);
      await new Promise((r) => setTimeout(r, 500));
      running--;
      sent.push(v);
    };
    const { result } = renderHook(() => useDraft<number>(0, slow));
    for (const v of [1, 2, 3, 4]) act(() => result.current.change(v));
    expect(result.current.value).toBe(4);
    act(() => result.current.commit(5));
    await later(1100);
    expect({ sent, most }).toEqual({ sent: [1, 5], most: 1 });
    expect(result.current.value).toBe(0);
  });

  it("does not drop the last value of another key, nor stop after an error", async () => {
    const sent: string[] = [];
    const send = async (v: string) => {
      sent.push(v);
      if (v === "a1") throw new Error("unplugged");
    };
    const { result } = renderHook(() => useDraft<string>("", send, { keyOf: (v) => v[0] }));
    for (const v of ["a1", "a2", "b1", "b2"]) act(() => result.current.commit(v));
    await later(500);
    expect(sent).toEqual(["a1", "a2", "b2"]);
  });
});
