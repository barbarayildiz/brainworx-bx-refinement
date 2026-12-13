<h1 align="center">Brainworx Bx Refinement - Mid-Side Mastering Plugin on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-3fb950?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><i>Brainworx Bx Refinement - mid-side processing, stereo mastering, metering tools, VST plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Brainworx Bx Refinement on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Download for Windows 10/11</h2>

<p align="center">
  <a href="https://barbarayildiz.github.io/brainworx-bx-refinement/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Brainworx Bx Refinement

Brainworx Bx Refinement is a stereo mastering plugin from Brainworx that applies mid-side processing and built-in metering to polish finished mixes. It runs as a VST, VST3, and AAX plugin inside Windows digital audio workstations and hosts.

## Requirements
​
| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel or AMD dual-core | Quad-core or higher |
| RAM | 4 GB | 8 GB or more |
| GPU | Not required | Not required |
| Storage | 200 MB free | 500 MB free |
| Host | VST3 or AAX compatible DAW | 64-bit DAW with VST3 support |

## Recipes

### Recipe 1: Tame a wide stereo synth bed

Reduce an over-wide pad without collapsing the center vocal.

1. Load Bx Refinement on the synth bus and open the Mid-Side panel.
2. Lower the Side level by 1 to 2 dB while watching the stereo meter.
3. Nudge the Mono Maker dial up to around 120 Hz to keep lows centered.
4. A/B against bypass to confirm the vocal still sits forward.

**Gotcha:** Over-trimming Side dulls mono compatibility, so check the correlation meter before committing.

### Recipe 2: Center the low end before mastering

Anchor kick and bass in mono so the master translates on club systems.

1. Insert Bx Refinement as the last plugin before the limiter.
2. Raise the Mono Maker frequency until the bass meter reads mono.
3. Set the Side level slightly below unity for a tighter image.
4. Compare the low band with the metering bypassed.

**Gotcha:** Setting Mono Maker too high thins the kick, so stop around 140 to 160 Hz unless the mix needs it.

### Recipe 3: Balance mid and side with the metering view

Use the built-in meters to level the M and S channels deliberately.

1. Open the metering view and route the mix through Bx Refinement.
2. Play the loudest section and read the M and S level bars.
3. Trim the Side fader so the S bar sits below the M bar.
4. Fine-tune by 0.5 dB steps until the image feels stable.

**Gotcha:** The meters are peak-based, so a transient-heavy mix may read high on Side even when it sounds fine.

### Recipe 4: Apply gentle mastering glue on the master bus

Add light mid-side polish without pushing the mix into distortion.

1. Drop Bx Refinement onto the master insert chain.
2. Set a modest M/S balance and leave the mono maker at a low value.
3. Watch the output meter and keep headroom near minus 6 dB.
4. Bypass and A/B across the full track for consistency.
​
**Gotcha:** Stacking multiple mid-side plugins compounds side energy, so remove redundant ones earlier in the chain.

### Recipe 5: Save and recall a mastering preset per project

Reuse a trusted mastering setup across tracks in the same album.

1. Dial in your M/S and Mono Maker settings on the first track.
2. Open the preset menu in the plugin header and choose Save As.
3. Name the preset after the album or session.
4. Load it on subsequent tracks and adjust only the Side trim.

**Gotcha:** Presets store absolute gain values, so reset the output fader if a new track is mastered hotter.

### Recipe 6: Automate mid-side changes across a bridge
​
Shift the stereo image through a section without a second plugin instance.

1. Right-click the Side level control and choose host automation.
2. Arm the parameter in your DAW and record a lane over the bridge.
3. Draw a gentle rise into the chorus, then return to the verse value.
4. Play back with automation read enabled and check the meters.

**Gotcha:** Some DAWs quantize automation to the buffer size, so keep the curve smooth rather than stepped.

## FAQ

### Does Bx Refinement add latency I need to compensate for?

Yes, the plugin reports latency to the host, so enable plugin delay compensation in your DAW before mixing against the unprocessed signal.

### Can I use Bx Refinement on individual tracks instead of the master?

It works on any insert point, but mid-side level changes are most predictable on grouped buses or the master where the stereo image is stable.

### Which formats does Bx Refinement load in on Windows?

It installs as VST, VST3, and AAX, so it works in most 64-bit DAWs, including those that only accept VST3.
​
### How do I reset a single parameter without losing the whole preset?

Double-click or use the host's parameter reset on the individual control to return it to default while keeping other settings.

## Notes

Brainworx and Bx Refinement are trademarks of Brainworx. Windows is a trademark of Microsoft Corporation. Plugin formats and host compatibility are set by Brainworx and the DAW vendor.

<!-- m:379cb9f3b6 -->
