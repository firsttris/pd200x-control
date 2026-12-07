import { PD300X_FEATURES } from "@/lib/features";
import type { MockBackend } from "@/lib/mock/backend";

/** Makes the mock backend a PD300X: only mute, gain and the headphone volume are known (#28). */
export function asPd300x(backend: MockBackend) {
  backend.state.snapshot.device = { model: "PD300X", features: { ...PD300X_FEATURES } };
}
