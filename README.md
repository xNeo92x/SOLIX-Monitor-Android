# SOLIX Monitor for Android (GPUI)

**English** · [Deutsch](README.de.md)

Android version of SOLIX Monitor for the **Anker SOLIX Solarbank 4 E5000
Pro** – built with [GPUI](https://gpui.rs/) instead of Jetpack Compose. The
app reads live data directly via Modbus TCP on your local home network and
needs neither the Anker cloud nor Anker credentials.

The interface is **the same** as in
[SOLIX-Monitor-Desktop](https://github.com/xNeo92x/SOLIX-Monitor-Desktop):
both apps use the crates `solix-core` (Modbus, data model) and `solix-ui`
(GPUI interface) from the desktop repository. On narrow displays the layout
switches to a single column – just like the CSS media queries of the original
version.

## Features

- Live energy flow for PV, home, battery and grid with animated flow directions
- Battery level, charge/discharge status and operating mode
- Energy totals and technical device data
- Power history of the last 60 minutes (kept across restarts)
- Demo mode without a Solarbank
- Connection test and selectable refresh interval
- Light, dark and system theme
- Christmas theme from 24 to 26 December (string of lights, falling snow,
  snow-capped cards)
- English and German – picked automatically from the system language (other
  languages fall back to English)
- Modbus connections are – as before – routed explicitly over Wi-Fi, even if
  Android prefers mobile data
- **In-app updates**: compares the GitHub releases of this repository,
  downloads the new APK, verifies its SHA-256 checksum and opens the Android
  installer – on the first update Android asks once to allow SOLIX Monitor to
  install apps
- Read-only Modbus client (`FC03`/`FC04`)

## Technology

| Component                 | Purpose                                                    |
| ------------------------- | ---------------------------------------------------------- |
| `gpui-pre 0.3.12`         | GPUI snapshot from Zed (layout, rendering, events)         |
| `gpui-mobile`             | Android platform for GPUI: Vulkan/GL via wgpu, touch, IME  |
| `solix-ui` / `solix-core` | shared interface and logic from the desktop repository     |
| `src/lib.rs`              | `android_main`, Android `Host` (storage, keyboard, links, language) |
| `src/wifi.rs`             | binds Modbus sockets to Wi-Fi via `android_setsocknetwork` |
| `android/`                | slim Gradle host (NativeActivity from gpui-mobile)         |

Upstream GPUI does not (yet) officially support Android; the platform layer
comes from the community project
[gpui-mobile](https://github.com/itsbalamurali/gpui-mobile), pinned to one
exact commit.

## Language

The app follows the Android system language (`Locale.getDefault()`, which also
respects a per-app language on Android 13+): German for German locales,
English for everything else.

## Download the APK

Each release under **Releases** contains `solix-monitor-android-arm64.apk`
(Android 8.0+, 64-bit ARM). The app reports newer versions by itself.

Without a release: **Actions → Android Build & Release → Run workflow**, then
download the artifact `solix-monitor-android-arm64`.

### Signing

Since v0.2.1 the release APKs are signed with a fixed key
(SHA-256 `E5:B7:0C:4A:5C:7E:BC:7A:32:10:64:E4:85:42:42:36:EE:B8:C1:09:C9:BD:B6:66:C1:57:13:E7:EA:FD:6B:40`).
If you installed v0.2.0, uninstall the app once before installing v0.2.1;
after that, updates install directly on top.

Without a stored key, CI signs with a random debug key, and Android then only
accepts updates after uninstalling. For releases that can be updated in place,
store your own key as repository secrets:

```bash
keytool -genkeypair -v -keystore solix-release.jks -alias solix \
  -keyalg RSA -keysize 4096 -validity 36500
base64 -w0 solix-release.jks   # → secret SOLIX_KEYSTORE_BASE64
```

Further secrets: `SOLIX_KEYSTORE_PASSWORD`, `SOLIX_KEY_ALIAS`,
`SOLIX_KEY_PASSWORD`. Keep the `.jks` file safe and **do not** commit it.

## Building it yourself

Requirements:

- Rust stable (≥ 1.95) with `rustup target add aarch64-linux-android`
- `cargo install cargo-ndk`
- Android SDK 36 and NDK r28 (e.g. via Android Studio)
- JDK 17

```bash
git clone https://github.com/xNeo92x/SOLIX-Monitor-Android.git
cd SOLIX-Monitor-Android/android
export ANDROID_NDK_HOME=$HOME/Android/Sdk/ndk/28.2.13676358
./gradlew assembleDebug        # builds the Rust library first, then the APK
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

Windows PowerShell:

```powershell
Set-Location .\SOLIX-Monitor-Android\android
$env:ANDROID_NDK_HOME = "$env:LOCALAPPDATA\Android\Sdk\ndk\28.2.13676358"
.\gradlew.bat assembleDebug
```

Logs: `adb logcat -s solix-monitor`

### Developing the shared crates locally

If the desktop repository sits next to this one, changes to `solix-ui` can be
tested without a tag – temporarily in `Cargo.toml`:

```toml
solix-core = { path = "../SOLIX-Monitor-Desktop/crates/solix-core" }
solix-ui = { path = "../SOLIX-Monitor-Desktop/crates/solix-ui" }
```

### New release

1. Bump the version in `Cargo.toml` (also determines `versionName`/`versionCode`).
2. Commit, create the tag `vX.Y.Z` and push it.
3. The workflow builds the APK, creates `SHA256SUMS.txt` and publishes the release.

## Preparing the Solarbank

1. Open the Anker app and select the Solarbank.
2. Enable **Settings → Third-party control → Modbus TCP**.
3. Note the local IP address shown there.
4. In SOLIX Monitor, turn off demo mode and enter the IP.

Defaults are port `502` and device ID `1`.

## Privacy

Only connection settings and the power history are stored, in the app's
private storage. Communication happens directly between the phone and the
Solarbank; in addition, the update check queries `api.github.com` (can be
turned off). No telemetry, no cloud login.

## License

MIT. The Java host classes under `android/app/src/main/java/dev/gpui/mobile`
come from gpui-mobile (Apache-2.0), see `THIRD_PARTY_NOTICES.md`.
