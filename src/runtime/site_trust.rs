#[cfg(windows)]
fn attach_trust_handlers(wv: &WebView, trust: crate::browser::trust::Shared, private: bool) {
    use webview2_com::{
        LaunchingExternalUriSchemeEventHandler, Microsoft::Web::WebView2::Win32::*,
        ServerCertificateErrorDetectedEventHandler,
    };
    use wv2core::{Interface, PWSTR};
    let Ok(core) = (unsafe { wv.controller().CoreWebView2() }) else {
        return;
    };
    if let Ok(core18) = core.cast::<ICoreWebView2_18>() {
        let policy = trust.clone();
        let handler = LaunchingExternalUriSchemeEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            if policy.lock().unwrap().protocols.is_empty() {
                return Ok(());
            }
            unsafe {
                let mut ptr = PWSTR::null();
                args.Uri(&mut ptr)?;
                let Ok(uri) = url::Url::parse(&take_pwstr(ptr)) else {
                    return Ok(());
                };
                let mut origin = PWSTR::null();
                let mut gesture = Default::default();
                let _ = args.IsUserInitiated(&mut gesture);
                let from = if args.InitiatingOrigin(&mut origin).is_ok() {
                    take_pwstr(origin)
                } else {
                    String::new()
                };
                if policy
                    .lock()
                    .unwrap()
                    .protocol_blocked(&from, uri.scheme(), gesture.as_bool())
                {
                    args.SetCancel(true)?;
                }
                // Allowed requests still go through WebView2's confirmation and OS association.
            }
            Ok(())
        }));
        let mut token = Default::default();
        if let Err(e) = unsafe { core18.add_LaunchingExternalUriScheme(&handler, &mut token) } {
            tracing::warn!(error=%e,"could not attach external protocol restrictions");
        }
    }
    if private {
        return;
    }
    if let Ok(core14) = core.cast::<ICoreWebView2_14>() {
        let handler =
            ServerCertificateErrorDetectedEventHandler::create(Box::new(move |_, args| {
                use base64::Engine;
                use sha2::{Digest, Sha256};
                let Some(args) = args else { return Ok(()) };
                if trust.lock().unwrap().certificates.is_empty() {
                    return Ok(());
                }
                unsafe {
                    let mut status = Default::default();
                    args.ErrorStatus(&mut status)?;
                    if status != COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_IS_INVALID {
                        return Ok(());
                    }
                    let mut ptr = PWSTR::null();
                    args.RequestUri(&mut ptr)?;
                    let Some(origin) = crate::browser::trust::origin(&take_pwstr(ptr)) else {
                        return Ok(());
                    };
                    let cert = args.ServerCertificate()?;
                    let mut pem = PWSTR::null();
                    cert.ToPemEncoding(&mut pem)?;
                    let encoded = take_pwstr(pem)
                        .lines()
                        .filter(|l| !l.starts_with("-----"))
                        .collect::<String>();
                    let Ok(der) = base64::engine::general_purpose::STANDARD.decode(encoded) else {
                        return Ok(());
                    };
                    let key = format!("{origin} {:x}", Sha256::digest(der));
                    if trust.lock().unwrap().certificates.contains(&key) {
                        args.SetAction(COREWEBVIEW2_SERVER_CERTIFICATE_ERROR_ACTION_ALWAYS_ALLOW)?;
                    }
                }
                Ok(())
            }));
        let mut token = Default::default();
        if let Err(e) = unsafe { core14.add_ServerCertificateErrorDetected(&handler, &mut token) } {
            tracing::warn!(error=%e,"could not attach certificate policy");
        }
    }
}

#[cfg(windows)]
fn clear_certificate_decisions(wv: &WebView) {
    use webview2_com::{
        ClearServerCertificateErrorActionsCompletedHandler,
        Microsoft::Web::WebView2::Win32::ICoreWebView2_14,
    };
    use wv2core::Interface;
    if let Ok(core) =
        unsafe { wv.controller().CoreWebView2() }.and_then(|core| core.cast::<ICoreWebView2_14>())
    {
        let done =
            ClearServerCertificateErrorActionsCompletedHandler::create(Box::new(|result| result));
        if let Err(e) = unsafe { core.ClearServerCertificateErrorActions(&done) } {
            tracing::warn!(error=%e,"could not clear cached certificate decisions");
        }
    }
}

fn open_compatibility(target: &str, chrome: &WebView) {
    #[cfg(windows)]
    {
        use windows::{
            core::HSTRING,
            Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
        };
        let file = match target {
            "zones" => std::path::PathBuf::from(
                std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()),
            )
            .join(r"System32\inetcpl.cpl")
            .to_string_lossy()
            .into_owned(),
            "edge-settings" => "microsoft-edge:edge://settings/defaultBrowser".to_owned(),
            _ if crate::browser::trust::origin(target).is_some() => {
                format!("microsoft-edge:{target}")
            }
            _ => return,
        };
        let opened = unsafe {
            ShellExecuteW(
                None,
                windows::core::w!("open"),
                &HSTRING::from(file),
                None,
                None,
                SW_SHOWNORMAL,
            )
        };
        if opened.0 as isize > 32 {
            return;
        }
    }
    let _ = chrome.evaluate_script(
        "window.__neura.showError('Windows could not open this compatibility tool.')",
    );
}
