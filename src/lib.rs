//! SOLIX Monitor für Android.
//!
//! Die gesamte Oberfläche stammt aus `solix-ui` und ist damit identisch zur
//! Desktop-Version. Dieses Crate liefert nur den Android-spezifischen Teil:
//! den Einstieg über `android_main`, das Speicherverzeichnis, die
//! Bildschirmtastatur, das Öffnen von Links und die Modbus-Verbindung über
//! das WLAN.

// gpui-mobile verlinken, damit dessen JNI-Symbole im .so landen.
extern crate gpui_mobile;

#[cfg(target_os = "android")]
mod installer;
#[cfg(target_os = "android")]
mod wifi;

/// GitHub-Repository, dessen Releases die App auf neue APKs prüft.
pub const UPDATE_REPO: &str = "xNeo92x/SOLIX-Monitor-Android";
/// Dateiname der APK in jedem Release.
pub const UPDATE_ASSET: &str = "solix-monitor-android-arm64.apk";

#[cfg(target_os = "android")]
mod android {
    use std::path::PathBuf;
    use std::rc::Rc;
    use std::sync::Arc;

    use gpui::{App, AppContext as _, Application, Focusable, WindowOptions};
    use gpui_kit::component::Root;
    use gpui_mobile::android::jni;
    use solix_core::reader::Connector;
    use solix_ui::{Assets, Host, SolixApp, UpdateMode};

    use super::{UPDATE_ASSET, UPDATE_REPO, installer, wifi};

    struct AndroidHost {
        files_dir: Option<PathBuf>,
        connector: Arc<Connector>,
    }

    impl Host for AndroidHost {
        fn config_dir(&self) -> Option<PathBuf> {
            self.files_dir.clone()
        }

        fn persist_history(&self) -> bool {
            true
        }

        fn is_touch(&self) -> bool {
            true
        }

        fn safe_area(&self) -> (f32, f32, f32, f32) {
            jni::platform()
                .and_then(|platform| platform.primary_window())
                .map(|window| {
                    let insets = window.safe_area_insets_logical();
                    (insets.top, insets.bottom, insets.left, insets.right)
                })
                .unwrap_or((0., 0., 0., 0.))
        }

        fn connector(&self) -> Option<Arc<Connector>> {
            Some(self.connector.clone())
        }

        fn text_input_focused(&self, numeric: bool) {
            gpui_mobile::show_keyboard_with_type(if numeric {
                gpui_mobile::KeyboardType::NumberPad
            } else {
                gpui_mobile::KeyboardType::URL
            });
        }

        fn text_input_blurred(&self) {
            gpui_mobile::hide_keyboard();
        }

        fn open_url(&self, url: &str) {
            if let Err(error) = gpui_mobile::packages::url_launcher::launch_url(url) {
                log::warn!("Link konnte nicht geöffnet werden: {error}");
            }
        }

        fn update_repo(&self) -> &'static str {
            UPDATE_REPO
        }

        fn update_asset_name(&self) -> &'static str {
            UPDATE_ASSET
        }

        /// Die App lädt die APK selbst, prüft die Prüfsumme und übergibt sie
        /// dem Paketinstaller; der Benutzer bestätigt dort.
        fn update_mode(&self) -> UpdateMode {
            UpdateMode::PackageInstaller
        }

        fn install_update(&self, data: Vec<u8>) -> Result<(), String> {
            installer::install(data)
        }

        fn open_installer(&self) -> Result<(), String> {
            installer::open_installer()
        }
    }

    /// Einstieg: wird von `android-activity` auf einem eigenen Thread
    /// aufgerufen und kehrt erst zurück, wenn die Activity beendet wird.
    /// `Locale.getDefault().toLanguageTag()` – berücksichtigt auch die
    /// App-spezifische Sprache (Android 13+).
    fn system_locale() -> Option<String> {
        jni::with_env(|env| {
            let result = (|| -> ::jni::errors::Result<String> {
                let locale = env
                    .call_static_method(
                        ::jni::jni_str!("java/util/Locale"),
                        ::jni::jni_str!("getDefault"),
                        ::jni::jni_sig!("()Ljava/util/Locale;"),
                        &[],
                    )?
                    .l()?;
                let tag = env
                    .call_method(&locale, ::jni::jni_str!("toLanguageTag"), ::jni::jni_sig!("()Ljava/lang/String;"), &[])?
                    .l()?;
                let tag = env.cast_local::<::jni::objects::JString>(tag)?;
                tag.try_to_string(env)
            })();
            result.map_err(|error| {
                env.exception_clear();
                error.to_string()
            })
        })
        .map_err(|error| log::warn!("Systemsprache nicht ermittelbar: {error}"))
        .ok()
    }

    #[unsafe(no_mangle)]
    fn android_main(app: android_activity::AndroidApp) {
        android_logger::init_once(
            android_logger::Config::default()
                .with_max_level(log::LevelFilter::Info)
                .with_tag("solix-monitor"),
        );
        jni::install_panic_hook();

        let files_dir = app.internal_data_path().or_else(|| gpui_mobile::packages::path_provider::support_directory().ok());
        let _platform = jni::init_platform(&app);
        let Some(shared) = jni::shared_platform() else {
            log::error!("GPUI-Plattform konnte nicht initialisiert werden");
            return;
        };
        // Eigene Versionsnummer der App (nicht die der gemeinsamen Crates).
        solix_core::version::Version::set_current(env!("CARGO_PKG_VERSION"));
        // APK eines bereits installierten Updates aufräumen.
        installer::clean_up();
        // Systemsprache: Deutsch, sonst Englisch.
        let language = solix_core::i18n::init(system_locale());
        log::info!("Sprache: {}", language.code());

        let host: Rc<dyn Host> = Rc::new(AndroidHost {
            files_dir,
            connector: Arc::new(wifi::connect_via_wifi),
        });

        Application::with_platform(shared.into_rc()).with_assets(Assets).run(move |cx: &mut App| {
            solix_ui::init(cx);
            let solix = cx.new(|cx| SolixApp::new(host.clone(), cx));
            let result = cx.open_window(WindowOptions { window_bounds: None, ..Default::default() }, {
                let solix = solix.clone();
                move |window, cx| {
                    let focus = solix.focus_handle(cx);
                    window.focus(&focus, cx);
                    cx.new(|cx| Root::new(solix.clone(), window, cx))
                }
            });
            if let Err(error) = result {
                log::error!("Fenster konnte nicht geöffnet werden: {error:#}");
            }
            cx.activate(true);
        });
    }
}
