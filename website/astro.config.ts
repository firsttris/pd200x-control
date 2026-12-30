// docs/ as a website at https://firsttris.github.io/pd200x-control/; most of it comes from
// @speicherstadt/docs (Speicherstadt/bausteine). .github/workflows/docs.yml publishes it.
import { docsConfig } from "@speicherstadt/docs";
import { defineConfig } from "astro/config";
import { footer } from "./src/footer.ts";
import { nav } from "./src/nav.ts";
import { DESCRIPTION, LANGUAGES, REPO, SITE, structuredData } from "./src/site.ts";

// The preview picture of a shared link (docs/social-preview.png, app/scripts/screenshots.mjs)
const preview = [
  ["property", "og:image:width", "1280"],
  ["property", "og:image:height", "640"],
  [
    "property",
    "og:image:alt",
    "pd200x-control: Linux app for the Maono PD200X microphone, next to its basics page with live level, gain and a test recording",
  ],
] as const;

export default defineConfig(
  docsConfig({
    site: SITE,
    title: "pd200x-control",
    description: DESCRIPTION,
    languages: LANGUAGES,
    // The app's blue; as text 4.7:1 on white, 8.8:1 on black
    accent: { light: "#2f6fe0", dark: "#6ea8ff", button: true },
    repo: REPO,
    nav,
    // The pages use the anchors pymdownx.slugs made (umlauts stay)
    anchors: "unicode",
    movedAnchors: {
      // Repeated the start page
      overview: { "in-one-minute": "index#your-maono-microphone-at-home-on-linux" },
      // Repeated the app page; the code says the rest (app/src-tauri/src/lib.rs)
      "how-it-works": { "startup-visibility": "app#start-in-the-tray" },
    },
    footer,
    // What the old site served from docs/; banner.png (README only) stays out
    files: ["screenshot-*.png", "social-preview.png", "assets/icon.svg"],
    pictures: "screenshot-*.png",
    previewImage: "social-preview.png",
    structuredData,
    starlight: {
      logo: { src: "../docs/assets/icon.svg" },
      head: preview.map(([key, name, content]) => ({ tag: "meta", attrs: { [key]: name, content } })),
      customCss: ["./src/styles/start.css"],
    },
  }),
);
