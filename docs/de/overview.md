---
title: Übersicht
description: >-
  Alle Seiten der Doku von pd200x-control auf einen Blick: Installation, die App, ein leises Mikrofon,
  Kommandozeile, FAQ, Funktionsweise und Entwicklung.
---

# Übersicht { #overview }

pd200x-control steuert die USB-Mikrofone **Maono PD200X und PD200XS** unter Linux, experimentell auch
[PD100X und PD300X](../faq.md#does-it-work-with-the-pd100x). MAONOs eigene App, MAONO Link, gibt es nur
für Windows. Die verlinkten Seiten sind auf Englisch.

Auch als Website mit Suche: **https://firsttris.github.io/pd200x-control/de/**

![Die Seite „Grundlagen“: Live-Pegel, Mikrofon-Gain auf 100, Mikrofon-Lautstärke (System) auf 175 %, Mithören, Rauschunterdrückung und eine laufende Probeaufnahme](../screenshot-basics.png)

| | |
|---|---|
| [Installation](../installation.md) | AppImage, .deb, .rpm, Flatpak, die Kommandozeile, die udev-Regel, aus dem Quellcode bauen |
| [Die App](../app.md) | jede Seite: Grundlagen, Klang, Licht, Menü und Tray |
| [Ein leises Mikrofon](../quiet-microphone.md) | warum das PD200X unter Linux leise ist und wie du auf einen guten Pegel kommst |
| [Kommandozeile](../command-line.md) | jeder `pd200x`-Befehl |
| [FAQ und Fehlersuche](../faq.md) | kurze Antworten und was du tust, wenn etwas nicht geht |
| [So funktioniert es](../how-it-works.md) | USB-Protokoll, PipeWire, was wo gespeichert wird, Architektur |
| [Entwicklung](../development.md) | Einrichtung, `just`-Rezepte, Tests, Mock-Backend, Screenshots, Releases |

## In einer Minute { #in-one-minute }

- **Alles, was MAONO Link einstellt:** Gain, Stummschalten, Mithören und Kopfhörerlautstärke,
  Rauschunterdrückung, die acht EQ-Profile des Mikrofons, ein 7-Band-EQ (fünf parametrische Bänder,
  Hochpass, Tiefpass), Kompressor, Limiter und Leuchtring.
- **Zeigt den echten Stand:** Die App fragt beim Einstecken die Einstellungen des Mikrofons ab, auch wenn
  du sie mit MAONO Link unter Windows oder am Drehknopf geändert hast.
- **Für ein leises dynamisches Mikrofon:** Sie zeigt, wo deine Stimme ihre Spitzen hat, hebt die
  Mikrofon-Lautstärke (System) über 100 % und findet aus fünf Sekunden Sprache die richtige Einstellung.
- **Hör, was die anderen hören:** Die Probeaufnahme enthält die Systemlautstärke, das Mithören über den
  Kopfhörer nicht.
- **Nichts im Hintergrund:** Das Mikrofon behält seine Einstellungen selbst. Es gibt keinen Daemon und
  keine Cloud.
