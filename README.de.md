# SOLIX Monitor für Android (GPUI)

[English](README.md) · **Deutsch**

Android-Version des SOLIX Monitor für die **Anker SOLIX Solarbank 4 E5000
Pro** – gebaut mit [GPUI](https://gpui.rs/) statt Jetpack Compose. Die App
liest die Live-Daten direkt per Modbus TCP im lokalen Heimnetz und benötigt
weder die Anker-Cloud noch Anker-Zugangsdaten.

Die Oberfläche ist **dieselbe** wie in
[SOLIX-Monitor-Desktop](https://github.com/xNeo92x/SOLIX-Monitor-Desktop):
Beide Apps verwenden die Crates `solix-core` (Modbus, Datenmodell) und
`solix-ui` (GPUI-Oberfläche) aus der Desktop-Repo. Auf schmalen Displays
ordnet sich das Layout – wie die CSS-Media-Queries der Originalversion –
einspaltig an.

## Funktionen

- Live-Energiefluss für PV, Haus, Batterie und Netz mit animierten Flussrichtungen
- Akkustand, Lade-/Entladestatus und Betriebsmodus
- Gesamtenergien und technische Gerätedaten
- Leistungsverlauf der letzten 60 Minuten (bleibt über Neustarts erhalten)
- Demo-Modus ohne Solarbank
- Verbindungstest und frei wählbares Aktualisierungsintervall
- Hell-/Dunkel-/Systemmodus
- Weihnachts-Theme vom 24. bis 26. Dezember (Lichterkette, Schneefall,
  verschneite Karten)
- Deutsch und Englisch – automatisch nach Systemsprache (andere Sprachen → Englisch)
- Modbus-Verbindungen werden – wie bisher – explizit über das WLAN geleitet,
  auch wenn Android mobile Daten bevorzugt
- **Updates in der App**: gleicht die GitHub-Releases dieser Repo ab, lädt
  die neue APK, prüft die SHA-256-Prüfsumme und öffnet den Android-Installer –
  beim ersten Update fragt Android einmalig, ob SOLIX Monitor Apps
  installieren darf
- Rein lesender Modbus-Client (`FC03`/`FC04`)

## Technik

| Baustein                  | Aufgabe                                                   |
| ------------------------- | --------------------------------------------------------- |
| `gpui-pre 0.3.12`         | GPUI-Snapshot von Zed (Layout, Rendering, Events)         |
| `gpui-mobile`             | Android-Plattform für GPUI: Vulkan/GL über wgpu, Touch, IME |
| `solix-ui` / `solix-core` | gemeinsame Oberfläche und Logik aus der Desktop-Repo      |
| `src/lib.rs`              | `android_main`, Android-`Host` (Speicherort, Tastatur, Links, Sprache) |
| `src/wifi.rs`             | bindet Modbus-Sockets per `android_setsocknetwork` ans WLAN |
| `android/`                | schlanker Gradle-Host (NativeActivity aus gpui-mobile)    |

Upstream-GPUI unterstützt Android (noch) nicht offiziell; die Plattformschicht
kommt aus dem Community-Projekt
[gpui-mobile](https://github.com/itsbalamurali/gpui-mobile), das auf exakt
eine Commit-ID festgelegt ist.

## Sprache

Die App folgt der Android-Systemsprache (`Locale.getDefault()`, ab Android 13
auch die app-spezifische Sprache): Deutsch bei deutschem Gebietsschema, sonst
Englisch.

## APK herunterladen

Unter **Releases** liegt für jede Version `solix-monitor-android-arm64.apk`
(Android 8.0+, 64-Bit-ARM). Neuere Versionen meldet die App selbst.

Ohne Release: **Actions → Android Build & Release → Run workflow**, danach
das Artefakt `solix-monitor-android-arm64` herunterladen.

### Signatur

Ab v0.2.1 sind die Release-APKs mit einem festen Schlüssel signiert
(SHA-256 `E5:B7:0C:4A:5C:7E:BC:7A:32:10:64:E4:85:42:42:36:EE:B8:C1:09:C9:BD:B6:66:C1:57:13:E7:EA:FD:6B:40`).
Wer v0.2.0 installiert hat, muss die App für v0.2.1 einmal deinstallieren;
danach lassen sich Updates direkt darüber installieren.

Ohne hinterlegten Schlüssel signiert die CI mit einem zufälligen
Debug-Schlüssel. Android lässt Updates dann nur nach Deinstallation zu. Für
dauerhaft aktualisierbare Releases einen eigenen Schlüssel als
Repository-Secrets hinterlegen:

```bash
keytool -genkeypair -v -keystore solix-release.jks -alias solix \
  -keyalg RSA -keysize 4096 -validity 36500
base64 -w0 solix-release.jks   # → Secret SOLIX_KEYSTORE_BASE64
```

Weitere Secrets: `SOLIX_KEYSTORE_PASSWORD`, `SOLIX_KEY_ALIAS`,
`SOLIX_KEY_PASSWORD`. Die `.jks`-Datei sicher aufbewahren und **nicht**
committen.

## Selbst bauen

Voraussetzungen:

- Rust stable (≥ 1.95) mit `rustup target add aarch64-linux-android`
- `cargo install cargo-ndk`
- Android SDK 36 und NDK r28 (z. B. über Android Studio)
- JDK 17

```bash
git clone https://github.com/xNeo92x/SOLIX-Monitor-Android.git
cd SOLIX-Monitor-Android/android
export ANDROID_NDK_HOME=$HOME/Android/Sdk/ndk/28.2.13676358
./gradlew assembleDebug        # baut zuerst die Rust-Bibliothek, dann die APK
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

Windows PowerShell:

```powershell
Set-Location .\SOLIX-Monitor-Android\android
$env:ANDROID_NDK_HOME = "$env:LOCALAPPDATA\Android\Sdk\ndk\28.2.13676358"
.\gradlew.bat assembleDebug
```

Logs: `adb logcat -s solix-monitor`

### Gemeinsame Crates lokal mitentwickeln

Liegt die Desktop-Repo daneben, lassen sich Änderungen an `solix-ui` ohne
Tag testen – in `Cargo.toml` vorübergehend:

```toml
solix-core = { path = "../SOLIX-Monitor-Desktop/crates/solix-core" }
solix-ui = { path = "../SOLIX-Monitor-Desktop/crates/solix-ui" }
```

### Neues Release

1. Version in `Cargo.toml` anheben (bestimmt auch `versionName`/`versionCode`).
2. Committen, Tag `vX.Y.Z` setzen und pushen.
3. Der Workflow baut die APK, erzeugt `SHA256SUMS.txt` und veröffentlicht das Release.

## Solarbank vorbereiten

1. Anker-App öffnen und die Solarbank auswählen.
2. **Einstellungen → Steuerung durch Drittanbieter → Modbus TCP** aktivieren.
3. Die dort angezeigte lokale IP-Adresse notieren.
4. In SOLIX Monitor den Demo-Modus deaktivieren und die IP eintragen.

Standardwerte sind Port `502` und Geräte-ID `1`.

## Datenschutz

Gespeichert werden ausschließlich Verbindungseinstellungen und der
Leistungsverlauf im privaten App-Speicher. Die Kommunikation erfolgt direkt
zwischen Smartphone und Solarbank; zusätzlich fragt die Update-Prüfung
`api.github.com` ab (abschaltbar). Keine Telemetrie, keine Cloud-Anmeldung.

## Lizenz

MIT. Die Java-Hostklassen unter `android/app/src/main/java/dev/gpui/mobile`
stammen aus gpui-mobile (Apache-2.0), siehe `THIRD_PARTY_NOTICES.md`.
