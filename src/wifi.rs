//! Modbus-Verbindungen explizit über das WLAN leiten.
//!
//! Android bevorzugt mobile Daten, wenn das WLAN „kein Internet“ meldet oder
//! ein VPN aktiv ist. Die Solarbank ist aber nur im Heimnetz erreichbar. Wie
//! in der bisherigen Kotlin-Version wird der Socket deshalb an das WLAN-Netz
//! gebunden (`android_setsocknetwork`). Ohne WLAN wird normal verbunden.

use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::os::fd::AsRawFd;
use std::time::Duration;

use gpui_mobile::android::jni as jni_helpers;
use jni::objects::{JObject, JValue};
use socket2::{Domain, Socket, Type};

const TIMEOUT: Duration = Duration::from_secs(3);
const TRANSPORT_WIFI: i32 = 1;

pub fn connect_via_wifi(host: &str, port: u16) -> Result<TcpStream, String> {
    let addresses: Vec<SocketAddr> = (host, port)
        .to_socket_addrs()
        .map_err(|error| solix_core::tr!("Could not resolve address: {error}", "Adresse konnte nicht aufgelöst werden: {error}"))?
        .collect();
    let network = wifi_network_handle();
    if network.is_none() {
        log::debug!("Kein WLAN-Netz gefunden – Standardroute wird verwendet");
    }

    let mut last_error = None;
    for address in addresses {
        match connect(address, network) {
            Ok(stream) => return Ok(stream),
            Err(error) => last_error = Some(error),
        }
    }
    let reason = last_error.unwrap_or_else(|| solix_core::i18n::t("no valid address", "keine gültige Adresse").into());
    Err(solix_core::tr!("No connection to {host}:{port}: {reason}", "Keine Verbindung zu {host}:{port}: {reason}"))
}

fn connect(address: SocketAddr, network: Option<u64>) -> Result<TcpStream, String> {
    let socket = Socket::new(Domain::for_address(address), Type::STREAM, None).map_err(|error| error.to_string())?;
    if let Some(handle) = network {
        // SAFETY: gültiger Socket-Deskriptor; Netz-Handle stammt von Network.getNetworkHandle().
        let result = unsafe { ndk_sys::android_setsocknetwork(handle as ndk_sys::net_handle_t, socket.as_raw_fd()) };
        if result != 0 {
            log::warn!("Socket konnte nicht an das WLAN gebunden werden (Fehler {result})");
        }
    }
    socket.connect_timeout(&address.into(), TIMEOUT).map_err(|error| error.to_string())?;
    Ok(socket.into())
}

/// Liefert das Netz-Handle des ersten WLAN-Netzes (API 23+).
fn wifi_network_handle() -> Option<u64> {
    jni_helpers::with_env(|env| {
        let result = (|| -> jni::errors::Result<Option<u64>> {
            let activity = jni_helpers::activity(env).map_err(|_| jni::errors::Error::NullPtr("activity"))?;
            let name = env.new_string("connectivity")?;
            let manager = env
                .call_method(
                    &activity,
                    jni::jni_str!("getSystemService"),
                    jni::jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
                    &[JValue::Object(&name)],
                )?
                .l()?;
            if manager.is_null() {
                return Ok(None);
            }
            let networks = env
                .call_method(
                    &manager,
                    jni::jni_str!("getAllNetworks"),
                    jni::jni_sig!("()[Landroid/net/Network;"),
                    &[],
                )?
                .l()?;
            // Array über java.util.Arrays.asList als Liste durchlaufen.
            let list = env
                .call_static_method(
                    jni::jni_str!("java/util/Arrays"),
                    jni::jni_str!("asList"),
                    jni::jni_sig!("([Ljava/lang/Object;)Ljava/util/List;"),
                    &[JValue::Object(&networks)],
                )?
                .l()?;
            let size = env.call_method(&list, jni::jni_str!("size"), jni::jni_sig!("()I"), &[])?.i()?;
            for index in 0..size {
                let network: JObject = env
                    .call_method(
                        &list,
                        jni::jni_str!("get"),
                        jni::jni_sig!("(I)Ljava/lang/Object;"),
                        &[JValue::Int(index)],
                    )?
                    .l()?;
                let capabilities = env
                    .call_method(
                        &manager,
                        jni::jni_str!("getNetworkCapabilities"),
                        jni::jni_sig!("(Landroid/net/Network;)Landroid/net/NetworkCapabilities;"),
                        &[JValue::Object(&network)],
                    )?
                    .l()?;
                if capabilities.is_null() {
                    continue;
                }
                let is_wifi = env
                    .call_method(
                        &capabilities,
                        jni::jni_str!("hasTransport"),
                        jni::jni_sig!("(I)Z"),
                        &[JValue::Int(TRANSPORT_WIFI)],
                    )?
                    .z()?;
                if is_wifi {
                    let handle = env
                        .call_method(&network, jni::jni_str!("getNetworkHandle"), jni::jni_sig!("()J"), &[])?
                        .j()?;
                    return Ok(Some(handle as u64));
                }
            }
            Ok(None)
        })();
        match result {
            Ok(handle) => Ok(handle),
            Err(error) => {
                env.exception_clear();
                Err(error.to_string())
            }
        }
    })
    .map_err(|error| log::warn!("WLAN-Netz konnte nicht ermittelt werden: {error}"))
    .ok()
    .flatten()
}
