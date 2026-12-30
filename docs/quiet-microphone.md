---
description: >-
  Why the Maono PD200X is quiet over USB on Linux and how to get a good level: distance, gain, system volume and level finder.
---

# A quiet microphone

**The PD200X and PD200XS are dynamic microphones: over USB they are quiet, even at full gain.** Nothing is
set wrong.

## Check where you are

Speak normally and watch the live level on the basics page. Speech peaks belong at **−12 to −6 dB**. With
gain and system volume at 100 many people land around −20 dB: too quiet for others, and apps with
automatic gain raise the noise with you.

## What helps, in this order

1. **Speak into the top**, not the side, from 3 to 8 cm. Halving the distance gives about +6 dB without
   extra noise, more than anything else.
2. **Gain up.** It adds less noise than software amplification.
3. **System volume above 100 %** (*Microphone volume (system)* on the basics page). KDE shows the same
   setting but stops at 150 %; the app goes to 200 %.

    | Volume | Amplification |
    |---|---|
    | 150 % | about +10.6 dB |
    | 175 % | about +14.6 dB |
    | 200 % | +18 dB |

4. **Or press Find my level:** five seconds of speech, and it proposes both values for peaks near −9 dB.
5. **Check with a test recording.**

> [!WARNING]
> **Calls turn it down again**, often to about 80 %. Turn on **Protect from apps** next to the volume, and
> the limiter as a safety net.

> [!TIP]
> With a raised volume, loud laughs can clip: turn on the **limiter** (around −3 dB). The **compressor**
> (around −20 dB) evens out quiet and loud passages.

## Why the headphones do not get louder

The monitoring comes straight from the microphone, before the system volume is applied. The test recording
contains it.

## Why it is so quiet

Dynamic capsules give little signal, and the microphone's preamp stops at about +42 dB. It is the same on
Windows.

## XLR

Over XLR, an interface with a strong preamp (60 dB or more) or a booster such as a Cloudlifter solves it in
hardware. The app's settings only apply over USB.
