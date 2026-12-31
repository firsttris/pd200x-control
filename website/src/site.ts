/** What the website says about itself, for astro.config.ts, the content collection and the check. */
export const SITE = "https://firsttris.github.io/pd200x-control";
export const REPO = "https://github.com/firsttris/pd200x-control";
export const RELEASE = `${REPO}/releases/latest`;

export const LANGUAGES = { en: "English", de: "Deutsch" };

export const DESCRIPTION =
  "Linux app for the Maono PD200X and PD200XS USB microphone (experimentally PD100X and PD300X): gain, headphone monitoring, noise cancellation, EQ, compressor, limiter and the RGB ring light, a live level meter, a test recording and a level finder for quiet dynamic microphones. Desktop app and CLI, written in Rust.";

/** https://schema.org/SoftwareApplication on the start page: pd200x-control as a free application */
const application = (lang: string, description: string) => ({
  "@context": "https://schema.org",
  "@type": "SoftwareApplication",
  name: "pd200x-control",
  url: `${SITE}/${lang === "en" ? "" : `${lang}/`}`,
  description,
  applicationCategory: "MultimediaApplication",
  operatingSystem: "Linux",
  inLanguage: lang,
  isAccessibleForFree: true,
  license: "https://www.gnu.org/licenses/gpl-3.0.html",
  downloadUrl: RELEASE,
  installUrl: `${SITE}/installation.html`,
  offers: { "@type": "Offer", price: "0", priceCurrency: "EUR" },
});

export const structuredData = {
  en: application("en", DESCRIPTION),
  de: application(
    "de",
    "Linux-App für die USB-Mikrofone Maono PD200X und PD200XS (experimentell PD100X und PD300X): Gain, Mithören, Rauschunterdrückung, EQ, Kompressor, Limiter, RGB-Leuchtring, Live-Pegel, Probeaufnahme und Pegel einmessen. Desktop-App und Kommandozeile, in Rust geschrieben.",
  ),
};
