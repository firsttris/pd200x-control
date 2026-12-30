import type { Nav } from "@speicherstadt/docs";

/**
 * The sidebar: file without .md, then its English and German name, also the title of a page without its own `title:`.
 * A new page in docs/ is added here.
 */
export const nav: Nav = [
  ["index", "Start", "Start"],
  ["overview", "Overview", "Übersicht"],
  ["installation", "Installation", "Installation"],
  {
    label: ["Using it", "Benutzen"],
    items: [
      ["app", "The app", "Die App"],
      ["quiet-microphone", "A quiet microphone", "Ein leises Mikrofon"],
      ["command-line", "Command line", "Kommandozeile"],
      ["faq", "FAQ and troubleshooting", "FAQ und Fehlersuche"],
    ],
  },
  ["how-it-works", "How it works", "So funktioniert es"],
  ["development", "Development", "Entwicklung"],
];
