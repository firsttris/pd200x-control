/**
 * What the plugged-in model is known to understand (`registers::Features` in the core). Without a
 * microphone everything counts as known: the controls are off for that reason already.
 */
import type { Change, Features, Snapshot } from "./bindings";

export const ALL_FEATURES: Features = {
  mute: true,
  gain: true,
  monitor: true,
  headphone: true,
  noiseCancellation: true,
  eq: true,
  dynamics: true,
  lighting: true,
};

/** The PD300X: only what its register sweeps showed (#28). */
export const PD300X_FEATURES: Features = {
  ...ALL_FEATURES,
  monitor: false,
  noiseCancellation: false,
  eq: false,
  dynamics: false,
  lighting: false,
};

export function featuresOf(snapshot: Snapshot | undefined): Features {
  return snapshot?.device?.features ?? ALL_FEATURES;
}

/** The model's name, `PD200X` until one is plugged in. */
export function modelOf(snapshot: Snapshot | undefined): string {
  return snapshot?.device?.model ?? "PD200X";
}

/** The feature a change needs, like `changes::setting` in the core. */
export function featureOf(change: Change): keyof Features {
  switch (change.kind) {
    case "mute":
    case "gain":
    case "monitor":
    case "headphone":
    case "noiseCancellation":
      return change.kind;
    case "ncStrength":
      return "noiseCancellation";
    case "eqBand":
      return "eq";
    case "compressor":
    case "limiter":
      return "dynamics";
    default:
      return "lighting";
  }
}
