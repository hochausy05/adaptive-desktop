# POC-02A - Audio endpoint discovery and switching

Execute only after ENV-01 is accepted. Read audio requirements in PRD,
architecture, acceptance and POC gates. The user uses laptop speakers
and a separate Bluetooth headset.

## Goals

- Enumerate active render endpoints.
- Confirm the correct laptop speaker and Bluetooth Stereo endpoint.
- Distinguish Stereo/A2DP from Hands-Free/HFP.
- Test default endpoint switching behind an isolated adapter.
- Read back default endpoint and volume after switching.

## Work

1.  Enumerate `eRender` endpoints with `DEVICE_STATE_ACTIVE`; also
    record inactive endpoints for diagnostics but do not offer them as
    switch targets.
2.  Subscribe to `IMMNotificationClient` state/default-device changes.
3.  Inspect endpoint IDs and properties. Friendly names may help but are
    not sole proof of Stereo versus Hands-Free. Ask PO to confirm which
    endpoint is the music Stereo endpoint.
4.  Store the confirmed endpoint IDs locally for the speaker/Bluetooth
    pair.
5.  Prototype default switching in an isolated adapter. `IPolicyConfig`
    is undocumented as a general public setter; do not spread it through
    the codebase. Obtain review before production use.
6.  Switch intended Console and Multimedia roles; do not change
    Communications role unless PO explicitly opts in.
7.  Read back `GetDefaultAudioEndpoint` and compare endpoint ID. Only
    report success after a match.
8.  Read target endpoint volume using
    `IAudioEndpointVolume::GetMasterVolumeLevelScalar`; do not rewrite
    volume as part of the switch.
9.  Test Bluetooth off/on, Stereo and Hands-Free endpoints, reconnect
    with changed endpoint ID, failure and native Settings fallback.
10. Verify Brave and Spotify behavior. Apps pinned to their own endpoint
    may not follow the default switch; report actual results.

## Safety

No driver modifications, registry hacks, forced admin, third-party audio
service or false success message.

## Deliverable

Create `docs/POC-02A-REPORT.md` with endpoint classification evidence,
role behavior, read-back, volume and fallback. Status TECHNICAL REVIEW
PENDING or BLOCKED.
