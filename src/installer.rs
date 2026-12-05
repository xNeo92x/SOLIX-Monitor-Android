//! Übergibt geladene Update-APKs an den Paketinstaller von Android
//! (Java-Seite: `de.solixmonitor.android.UpdateInstaller`).

use std::path::PathBuf;

use ::jni::objects::{JString, JValue};
use gpui_mobile::android::jni as host;
use solix_core::i18n::t;

const CLASS: &str = "de.solixmonitor.android.UpdateInstaller";
const FILE_NAME: &str = "solix-monitor-update.apk";

/// Pfad der geladenen Update-APK im Cache der App.
pub fn apk_path() -> Result<PathBuf, String> {
    host::with_env(|env| {
        let class = host::find_app_class(env, CLASS)?;
        let activity = host::activity(env)?;
        let result = (|| -> ::jni::errors::Result<String> {
            let dir = env
                .call_static_method(
                    &class,
                    ::jni::jni_str!("updateDir"),
                    ::jni::jni_sig!("(Landroid/content/Context;)Ljava/lang/String;"),
                    &[JValue::Object(&activity)],
                )?
                .l()?;
            let dir = env.cast_local::<JString>(dir)?;
            dir.try_to_string(env)
        })();
        result.map(|dir| PathBuf::from(dir).join(FILE_NAME)).map_err(|error| {
            env.exception_clear();
            error.to_string()
        })
    })
}

/// Speichert die (bereits geprüfte) APK und öffnet den Installationsdialog.
pub fn install(data: Vec<u8>) -> Result<(), String> {
    let path = apk_path()?;
    let staged = path.with_extension("part");
    std::fs::write(&staged, &data)
        .and_then(|()| std::fs::rename(&staged, &path))
        .map_err(|error| tr_io(error))?;
    open_installer()
}

/// Öffnet den Installationsdialog für die bereits geladene APK.
pub fn open_installer() -> Result<(), String> {
    let path = apk_path()?;
    let status = host::with_env(|env| {
        let class = host::find_app_class(env, CLASS)?;
        let activity = host::activity(env)?;
        let jpath = env.new_string(path.to_string_lossy()).map_err(|error| error.to_string())?;
        env.call_static_method(
            &class,
            ::jni::jni_str!("install"),
            ::jni::jni_sig!("(Landroid/content/Context;Ljava/lang/String;)I"),
            &[JValue::Object(&activity), JValue::Object(&jpath)],
        )
        .and_then(|value| value.i())
        .map_err(|error| {
            env.exception_describe();
            env.exception_clear();
            error.to_string()
        })
    })?;
    match status {
        // 0: Dialog offen, 1: Einstellungen für "Unbekannte Apps" offen.
        0 | 1 => Ok(()),
        _ => Err(t(
            "The downloaded update is no longer available – please check for updates again.",
            "Das geladene Update ist nicht mehr vorhanden – bitte erneut nach Updates suchen.",
        )
        .into()),
    }
}

/// Entfernt eine übrig gebliebene APK (z. B. nach erfolgreichem Update).
pub fn clean_up() {
    if let Ok(path) = apk_path() {
        let _ = std::fs::remove_file(path);
    }
}

fn tr_io(error: std::io::Error) -> String {
    solix_core::tr!("Update could not be saved: {error}", "Update konnte nicht gespeichert werden: {error}")
}
