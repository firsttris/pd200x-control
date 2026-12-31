import type { Footer } from "@speicherstadt/docs";
import { RELEASE, REPO } from "./site.ts";

export const footer: Footer = {
  claim: { en: "The Maono PD200X and PD200XS on Linux.", de: "Das Maono PD200X und PD200XS unter Linux." },
  columns: [
    {
      title: { en: "Project", de: "Projekt" },
      links: [
        { label: { en: "Source on GitHub", de: "Quellcode auf GitHub" }, href: REPO },
        { label: { en: "Latest release", de: "Neueste Version" }, href: RELEASE },
      ],
    },
  ],
  legal: {
    text: { en: "GPL-3.0 · © Tristan Teufel and contributors", de: "GPL-3.0 · © Tristan Teufel und Mitwirkende" },
    links: [],
  },
};
