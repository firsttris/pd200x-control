import { expect, it } from "vitest";
import cases from "../../../shared-cases/commands.json";
import { createMockBackend } from "./backend";

type Step = [cmd: string, args: Record<string, unknown>, result?: { ok?: unknown; error?: string }];

// The hub runs the same file (src-tauri/src/hub/tests/shared_cases.rs), so the two cannot drift apart.
it.each(cases)("shared case: $name", async ({ steps }) => {
  const backend = createMockBackend();
  backend.state.latency = 0;
  for (const [cmd, args, result] of steps as Step[]) {
    const answer = backend.invoke(cmd, args);
    const step = JSON.stringify([cmd, args]);
    if (result?.error) await expect(answer, step).rejects.toMatchObject({ kind: result.error });
    else if (result?.ok) await expect(answer, step).resolves.toMatchObject(result.ok);
    else await answer;
  }
});
