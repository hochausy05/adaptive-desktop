# Technical references v1.2

These official references describe API/framework contracts. They do not
prove that the proposed application integration works on the user’s
machine. Recheck version-specific behavior during each POC.

## Rust and Slint

- Rust Windows setup:
  https://learn.microsoft.com/en-us/windows/dev-environment/rust/setup
- Microsoft windows-rs: https://github.com/microsoft/windows-rs
- Slint Winit backend and renderer selection:
  https://docs.slint.dev/latest/docs/slint/guide/backends-and-renderers/backend_winit/
- Slint backends and renderers:
  https://docs.slint.dev/latest/docs/slint/guide/backends-and-renderers/backends_and_renderers/
- Slint Rust Cargo features, including raw-window-handle support:
  https://docs.rs/slint/latest/slint/docs/cargo_features/index.html
- Slint platform/backend integration:
  https://docs.slint.dev/latest/docs/rust/slint/platform/

## Win32, window styles and display

- SetWindowSubclass:
  https://learn.microsoft.com/en-us/windows/win32/api/commctrl/nf-commctrl-setwindowsubclass
- DefSubclassProc:
  https://learn.microsoft.com/en-us/windows/win32/api/commctrl/nf-commctrl-defsubclassproc
- Window features / layered windows / alpha hit-testing:
  https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features
- SetWinEventHook:
  https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwineventhook
- DWM window attributes including DWMWA_CLOAKED:
  https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute
- DwmGetWindowAttribute:
  https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmgetwindowattribute
- High DPI desktop development:
  https://learn.microsoft.com/en-us/windows/win32/hidpi/high-dpi-desktop-application-development-on-windows
- SetWindowPos:
  https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowpos

## Package identity and notifications

- Grant identity to non-packaged apps using external location (Sparse
  Package):
  https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/grant-identity-to-nonpackaged-apps
- Packaging overview / external location:
  https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/packaging/
- Add-AppxPackage:
  https://learn.microsoft.com/en-us/powershell/module/appx/add-appxpackage
- UserNotificationListener:
  https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.management.usernotificationlistener

## Audio

- Core Audio APIs:
  https://learn.microsoft.com/en-us/windows/win32/api/\_coreaudio/
- IMMNotificationClient:
  https://learn.microsoft.com/en-us/windows/win32/api/mmdeviceapi/nn-mmdeviceapi-immnotificationclient
- IMMDeviceEnumerator::EnumAudioEndpoints:
  https://learn.microsoft.com/en-us/windows/win32/api/mmdeviceapi/nf-mmdeviceapi-immdeviceenumerator-enumaudioendpoints
- IMMDevice::GetState:
  https://learn.microsoft.com/en-us/windows/win32/api/mmdeviceapi/nf-mmdeviceapi-immdevice-getstate
- IAudioEndpointVolume::GetMasterVolumeLevelScalar:
  https://learn.microsoft.com/en-us/windows/win32/api/endpointvolume/nf-endpointvolume-iaudioendpointvolume-getmastervolumelevelscalar

## Media and policy

- GlobalSystemMediaTransportControlsSessionManager:
  https://learn.microsoft.com/en-us/uwp/api/windows.media.control.globalsystemmediatransportcontrolssessionmanager
- Riot TFT developer/game policies:
  https://developer.riotgames.com/docs/tft
- Riot third-party applications:
  https://support.riotgames.com/en-us/riot/events/third-party-applications

Policy note: TFT live data and capture remain disabled until allowed use
is clearly verified. Do not assume OCR is exempt from policy.
