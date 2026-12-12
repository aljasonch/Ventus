# Security & Trust

Open **Settings → Security & Trust** in a regular window. All lists start empty. Rules are stored in the local profile's SQLite settings under `local_site_trust_v1`, outside the account sync and export payloads. Other windows refresh their settings when they regain focus.

## Open a Java application

1. Identify the file type in Downloads. For a **.jnlp** file, choose `javaws.exe` from an approved Web Start installation such as OpenWebStart. For a **.jar** file, choose `java.exe` or `javaw.exe` from a compatible Java installation. Ventus passes a JAR as a separate argument after `-jar`. Both launchers can be reset independently to Windows defaults.
2. Open the site. If an internal service requires plain HTTP, type its full address including `http://`. Use **Continue to HTTP** for one visit or add the exact origin under **Allow HTTP** for repeat visits. For example, use `http://office.example:8080`. A rule for this address excludes other ports, subdomains and HTTPS. Leave HTTPS-only mode enabled for other sites.
3. Download the file, review its source, select **Keep**, and open the completed file. Check the publisher and any security prompts in the Java launcher. Java versions, server access, and application signing requirements depend on the application.

### Optional repeat downloads

- **Keep Java downloads** accepts one HTTPS origin and one extension. The page and the final native download URL must share the origin. Existing target files, private tabs and origins with configured certificate exceptions keep the normal review flow. Unrelated downloads keep their normal behavior.
- **Open verified Java downloads** also requires a matching Keep rule, an explicit launcher, and a SHA-256 digest from a known-good copy or a trusted publisher. On Windows you can check a local file with `Get-FileHash -Algorithm SHA256 -LiteralPath "C:\path\to\file.jar"`. Compare it with a value you trust before adding a rule. Removing a Keep rule clears its associated hashes. Changing or resetting a launcher clears auto-open approvals for that file type only.
- When a download changes, the old digest cannot launch it automatically. JNLP files may contain a different session token on each visit. In that case, open each file manually. A hash covers the downloaded file only. Java Web Start can retrieve additional resources, so keep its security checks enabled.

## Other compatibility options

- **Certificate exceptions** take an HTTPS origin and the SHA-256 fingerprint of the server's leaf certificate. Verify it independently with the service administrator. Certificate rotation requires a new fingerprint. This applies to WebView2's invalid certificate status. Ventus does not override explicit name mismatch, expiry or revocation errors. WebView2 caches accepted certificates by host and certificate for the session. Removing an exception clears cached decisions through the browser window and its live WebViews. Java downloads on the affected host, across all ports, require review until the clear completes. If a clear fails, restart Ventus before relying on the change.
- **External protocols** restrict a named scheme such as `jnlp` to approved origins and user gestures. The scheme must already have an OS handler. WebView2 can still prompt or block the request. Deleting the last entry for a scheme restores WebView2's normal behavior. Use a current WebView2 runtime.
- **Show Edge shortcut** adds a button beside the address bar for a site. Edge controls IE mode and its enterprise site list. **Internet Options** opens Windows settings for administrator-managed security zones. Ventus does not write to Windows trust zones.
- A site that runs Java on its server needs no desktop Java launcher. A downloaded JNLP application is different from an embedded applet. A modern JDK alone does not include Java Web Start.

## Verification

Build the debug binary with `cargo build`. Run `python scripts/test-site-trust.py` on Windows with Python Playwright, cryptography, Rust and a JDK on PATH. The test uses a temporary profile, loopback HTTP and TLS servers, a compiled JAR and a recording JNLP launcher. It does not install a root certificate or execute a real JNLP application. Use `cargo test browser::trust` for rule validation, hash matching and file handling.

See [Microsoft Edge IE mode](https://learn.microsoft.com/en-us/deployedge/edge-ie-mode), [Oracle JDK migration guide](https://docs.oracle.com/en/java/javase/11/migrate/), [OpenWebStart guide](https://openwebstart.com/docs/OWSGuide.html).
