import { type QueryClient, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { toast } from "sonner";
import { m } from "@/paraglide/messages";
import { api, errorMessage } from "./api";
import { type Change, commands, type Level, type Profile, type Scene, type Slot, type Snapshot } from "./bindings";
import { withChange } from "./snapshot";

const SNAPSHOT = ["snapshot"] as const;

export function useSnapshot() {
  return useQuery({ queryKey: SNAPSHOT, queryFn: () => api.snapshot(), refetchInterval: 1000 });
}

/** Shows a change at once, sends it, and rolls back with a message if it fails. */
async function optimistic(client: QueryClient, update: (s: Snapshot) => Snapshot) {
  await client.cancelQueries({ queryKey: SNAPSHOT });
  const before = client.getQueryData<Snapshot>(SNAPSHOT);
  if (before) client.setQueryData(SNAPSHOT, update(before));
  return { before };
}

const refetches = new WeakMap<QueryClient, ReturnType<typeof setTimeout>>();

/** Reads the state again once no change follows for a moment: dragging sends a dozen a second. */
function refetchSoon(client: QueryClient) {
  clearTimeout(refetches.get(client));
  refetches.set(
    client,
    setTimeout(() => void client.invalidateQueries({ queryKey: SNAPSHOT }), 250),
  );
}

/** With `update` the change shows at once, so reading it back can wait. */
function useSnapshotMutation<V>(send: (v: V) => Promise<unknown>, update?: (s: Snapshot, v: V) => Snapshot) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: send,
    onMutate: (v: V) => (update ? optimistic(client, (s) => update(s, v)) : Promise.resolve({ before: undefined })),
    onError: (error, _v, ctx) => {
      if (ctx?.before) client.setQueryData(SNAPSHOT, ctx.before);
      toast.error(errorMessage(error));
    },
    onSettled: () => (update ? refetchSoon(client) : client.invalidateQueries({ queryKey: SNAPSHOT })),
  });
}

export function useApply() {
  return useSnapshotMutation((c: Change) => api.applyChange(c), withChange);
}

export function useApplyEq() {
  return useSnapshotMutation((id: string) => api.applyEq(id));
}

export function useSetBoost() {
  return useSnapshotMutation(
    (db: number) => api.setBoost(db),
    (s, db) => ({ ...s, boostDb: db }),
  );
}

export function useUnmuteSource() {
  return useSnapshotMutation(
    () => api.setSourceMuted(false),
    (s) => ({ ...s, sourceMuted: false }),
  );
}

export function useSaveProfile() {
  return useSnapshotMutation((name: string) => api.saveProfile(name));
}

/** Larger files are no EQ presets (those have about 2 kB) and are not read. */
const MAX_PRESET_BYTES = 256 * 1024;

async function importFile(file: File): Promise<{ name: string } | { failed: string }> {
  try {
    const text = file.size <= MAX_PRESET_BYTES ? await file.text() : "";
    return { name: (await api.importProfile(text, file.name.replace(/\.[^.]*$/, ""))).name };
  } catch (error) {
    return { failed: `${file.name}: ${errorMessage(error)}` };
  }
}

/** Imports the files one after the other; a bad one does not keep the others out. */
export function useImportProfiles() {
  return useSnapshotMutation(async (files: File[]) => {
    const names: string[] = [];
    const failed: string[] = [];
    for (const file of files) {
      const result = await importFile(file);
      if ("name" in result) names.push(result.name);
      else failed.push(result.failed);
    }
    if (names.length > 0) toast.success(m.sound_imported({ names: names.join(", ") }));
    // Last, so that they are on top of the stack
    for (const text of failed) toast.error(text);
  });
}

export function useRenameProfile() {
  return useSnapshotMutation(({ id, name }: { id: string; name: string }) => api.renameProfile(id, name));
}

/** Deletes at once and offers to take it back. */
export function useDeleteProfile() {
  const restore = useSnapshotMutation(({ profile, index }: { profile: Profile; index: number }) =>
    api.restoreProfile(profile, index),
  );
  return useSnapshotMutation(async ({ profile, index }: { profile: Profile; index: number }) => {
    await api.deleteProfile(profile.id);
    toast(m.sound_deleted({ name: profile.name }), {
      action: { label: m.common_undo(), onClick: () => restore.mutate({ profile, index }) },
      duration: 8000,
    });
  });
}

export function useExportProfile() {
  return useMutation({
    mutationFn: ({ id }: Profile) => api.exportProfile(id),
    onSuccess: (saved, { name }) => saved && toast.success(m.sound_profile_exported({ name })),
    onError: (error) => toast.error(errorMessage(error)),
  });
}

export function useSaveScene() {
  return useSnapshotMutation((name: string) => api.saveScene(name));
}

export function useApplyScene() {
  return useSnapshotMutation(async ({ id, name }: { id: string; name: string }) => {
    await api.applyScene(id);
    toast.success(m.scene_applied({ name }));
  });
}

/** Like [`useDeleteProfile`]. */
export function useDeleteScene() {
  const restore = useSnapshotMutation(({ scene, index }: { scene: Scene; index: number }) =>
    api.restoreScene(scene, index),
  );
  return useSnapshotMutation(async ({ scene, index }: { scene: Scene; index: number }) => {
    await api.deleteScene(scene.id);
    toast(m.scene_deleted({ name: scene.name }), {
      action: { label: m.common_undo(), onClick: () => restore.mutate({ scene, index }) },
      duration: 8000,
    });
  });
}

export function useRestoreOnConnect() {
  return useSnapshotMutation(
    (on: boolean) => api.setRestoreOnConnect(on),
    (s, on) => ({ ...s, settings: { ...s.settings, restoreOnConnect: on } }),
  );
}

export function useSetAutostart() {
  return useSnapshotMutation(
    (on: boolean) => api.setAutostart(on),
    (s, on) => ({ ...s, autostart: on }),
  );
}

const RECORDING = ["recording"] as const;

/** The test recordings; polled fast while it records or plays. */
export function useRecording() {
  return useQuery({
    queryKey: RECORDING,
    queryFn: () => api.recordingStatus(),
    refetchInterval: (q) => ((q.state.data?.state ?? "idle") === "idle" ? 1000 : 150),
  });
}

function useRecordingMutation<V = void>(send: (v: V) => Promise<unknown>) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: send,
    onError: (error) => toast.error(errorMessage(error)),
    onSettled: () => client.invalidateQueries({ queryKey: RECORDING }),
  });
}

export const useStartRecording = () => useRecordingMutation((slot: Slot) => api.startRecording(slot));
export const useStopRecording = () => useRecordingMutation(() => api.stopRecording());
export const usePlayRecording = () => useRecordingMutation((slot: Slot) => api.playRecording(slot));

export function useSetProtected() {
  return useSnapshotMutation(
    (on: boolean) => api.setProtected(on),
    (s, on) => ({ ...s, protected: on }),
  );
}

export function useApplyCalibration() {
  return useSnapshotMutation(({ gain, boostDb }: { gain: number; boostDb: number }) =>
    api.applyCalibration(gain, boostDb),
  );
}

const SILENT: Level = { currentDb: -60, peakDb: -60, clipping: false };
/** The live level, polled about 16 times a second while mounted. */
export function useLevel(intervalMs = 60): Level {
  const [level, setLevel] = useState<Level>(SILENT);
  useEffect(() => {
    let alive = true;
    const tick = async () => {
      try {
        const l = await commands.level();
        if (alive) setLevel(l);
      } catch {
        if (alive) setLevel(SILENT);
      }
    };
    void tick();
    const id = setInterval(tick, intervalMs);
    return () => {
      alive = false;
      clearInterval(id);
    };
  }, [intervalMs]);
  return level;
}
