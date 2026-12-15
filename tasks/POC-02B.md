# POC-02B - Media sessions and Sparse Package notifications

Execute only after ENV-01 is accepted. Read PRD, architecture,
acceptance and POC gates. Do not scrape Brave pages or access private
app databases.

## Part A: GSMTC media

1.  Prototype `GlobalSystemMediaTransportControlsSessionManager`.
2.  Test Spotify and Brave YouTube playback, metadata, artwork and
    supported controls.
3.  Record missing metadata/capabilities. Disable unsupported controls
    rather than simulating them.
4.  Test simultaneous sessions and active/recent session selection.

## Part B: Sparse Package identity

1.  Create a minimal identity package manifest for a disposable test
    app.
2.  Use a stable external staging folder,
    e.g. `D:\AdaptiveDesktop\staging`.
3.  Create/sign a development identity package with Windows SDK tools.
    Keep `.pfx` outside the repository; export/import only public `.cer`
    into `Cert:\CurrentUser\TrustedPeople` for per-user development
    where applicable.
4.  Ask PO before importing/trusting certificate or
    registering/unregistering package. Do not use machine-wide trust or
    admin unless explicitly approved.
5.  Register per user with
    `Add-AppxPackage -Path <identity.msix> -ExternalLocation <stable-staging-dir>`.
6.  Provide scripts for package build/sign/register/unregister and
    Debug/Release staging. Debug and Release executables are copied to
    the same ExternalLocation; do not make ExternalLocation depend on
    `target\debug` versus `target\release`.
7.  Re-register only when manifest, package identity/version or external
    location requires it. Record exact conditions.
8.  Verify `UserNotificationListener.RequestAccessAsync` granted, denied
    and revoked cases. Do not bypass consent.
9.  Test Brave/Facebook only as notifications exposed by Windows. No web
    scraping or reading page content.
10. If package identity or permission fails, disable notification
    aggregation gracefully and preserve native notifications.

## Deliverable

Create `docs/POC-02B-REPORT.md`, scripts with safe defaults,
package/manifest notes, exact registration steps, permission evidence
and uninstall/rollback. No private certificate key in Git. Status
TECHNICAL REVIEW PENDING or BLOCKED.
