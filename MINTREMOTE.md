# MintRemote

MintRemote is the MintOS fork of [Rubylight](https://github.com/RamazanKara/Rubylight),
licensed under GPL-3.0-only. Upstream copyright, attribution and third-party
notices remain in [LICENSE](LICENSE), [NOTICE](NOTICE) and the source files.

Our fork lives at <https://github.com/OFNEFO/MintRemote>. Host changes belong in
`rust/` and `www/`; the matching desktop/Android client is forked separately at
<https://github.com/OFNEFO/MintRemote-Client>.

## Current product changes

- Product name, window/console titles, installer and service display name: **MintRemote**.
- Default install folder: `C:\Program Files\MintRemote`.
- Installed profile: `C:\ProgramData\MintRemote\config`.
- Brand colour palette, application icon, favicon and console mark replaced.
- Upstream source comments, copyright headers and attribution links are kept intact.

## Pilot features already verified on Pushkina

- Installed Windows service with an automatically started virtual display driver.
- Hardware HEVC/H.264/AV1/PyroWave encoding on RTX 5060 Ti, HDR, 4:4:4 and VRR options.
- Browser console and browser WebRTC stream over LAN/Tailscale.
- **Remote Monitor** mode: a Nightjar client creates a separate virtual display
  (verified 1920×1200@60) that Windows uses as an extended monitor.
- File transfer folders, clipboard, touch/pen input and client-rendered cursor.
- Multi-monitor layouts, live `Ctrl+Alt+Shift+F1..F12` monitor switching, per-device
  and per-app stream presets.

## Known work items before release

- Rename packaged executables/artifacts and finish UI/docs strings outside `rust/`.
- Finish desktop client branding (`MintRemote-Client`) and then the Android client.
- Add a MintRemote file-exchange UI and the UAC/full-access shortcuts in the browser view.
- Measure and tune idle resource use after installation.
- Set up MintRemote-owned code signing for the installer and drivers.

The upstream README continues below for technical reference. Upstream links and
download badges are intentionally retained as attribution until the MintRemote
documentation site is published.
