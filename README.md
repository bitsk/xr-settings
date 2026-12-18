# xr-settings

The application launcher opens a declarative spatial settings panel. Its
`spatial_applet` connection negotiates layout and input with HyperSpace WM.
Closing the panel exits the process and releases its scene. The user service
`xr-settingsd` in the generic `xr-lumen-session` package owns settings access.

The panel requests a 1.34 × 0.79 m frame at 1.65 m with a 1248 × 736 logical
canvas. HyperSpace fits the panel to the available field of view. Navigation
and confirmation pages retain the same frame and controls. The tinted rail
distinguishes the active section, grouped facts are read-only, and cards
with chevrons open details. The visor is a generic illustration.

**我的设备** opens the installed release and storage summaries. **关于本机**
separates XR release metadata, the base OS and the running Linux version.
The broker reads the kernel and architecture from uname, memory from
MemTotal and disk accounting from the home filesystem. Personal folders
are measured on request. Hardware rows use the active display profile,
including left and right viewports when reported. Unreported values stay
unavailable. Component versions come from installed packages and the
locked inputs embedded by the shell or standalone companion build.

Search by Chinese title or pinyin. **空间布局** changes the size of new
application windows and the live taskbar mode. **应用与权限** lists visible
desktop applications. App details control startup in the XR session.
Default handlers use GIO associations for the displayed content types.
The XR window server reads the user’s `$XDG_CONFIG_HOME/xr/desktop.json`
on login and reads the initial size when creating a top-level window.

Open **知微助手** or run `xr-settings --zhiwei`. Choose a provider, cycle
through its models and save for the current desktop session or as the
default. The spatial keyboard enters a replacement API key. The panel
shows its length only. An empty field preserves the stored key. Verify a
saved key to fetch models. Re-read to discard unsaved edits. Deleting a
key and installing a checked DSH update require separate confirmations.
The debug console uses the same user service and also accepts model IDs.

The appearance page shows the renderer's advertised Aether presets and stores
the current theme under `$XDG_DATA_HOME/xr/themes`. The WM validates a saved
theme again before restoring it. Four companion skins and fullscreen
convergence apply to the live WM. Narrow-FOV safety retraction stays active.
Settings query NetworkManager, BlueZ, PipeWire, power profiles and
session-owned passthrough controls, and display observed horizontal FOV.
The current device control interface reports no writable optical IPD.
The privacy page can disable snapshot requests and displays the last 64 gate
events for this WM session. Entries contain only a sequence and decision.

The host regression uses the actual WM, component IPC, settings daemon,
applet and simulated controller. It checks accepted scene changes, four
skins and five presets, a saved-theme round trip, privacy and convergence,
process exit, and restoration of the baseline WM peer and FD counts.

```sh
python3 tests/desktop.py "$CARGO_TARGET_DIR/release" ../xr-session-manager/bin/xr-settingsd
```

The test needs the release builds of the WM's `cognitive_fixture` example,
`xr-shellctl` and `xr-settings`.

**显示与阅读** changes text styling, panel distance and desktop application
animations. **首页快捷项** chooses four shortcuts as a group. **输入偏好**
uses the running input service and Fcitx. **音频设备** lists available
PulseAudio-compatible routes and microphone mute. **通知管理** controls
desktop banners. Per-application permissions apply to portal clients only.

**用户账户** shows the current Linux identity. **访客空间** opens a temporary
editor with a private filesystem, bus and network namespace. The existing
Wayland seat and its clipboard are shared. This does not lock the owner out
or replace the logged-in user. **语言与时间** applies translation preferences
and TZ to new desktop applications. The XR interface remains in Chinese.

**系统更新** checks local signed media. Installing a system image requires
a provisioned redundant RAUC system and a verified compatible image. The
current single-root devices can inspect an archive without writing it.
Layout restore, preference restore, and removal of the current user's XR
preferences, saved themes, startup choices and assistant credentials have
separate confirmation screens. This last operation leaves documents, other
applications, hardware pairing and calibration intact.
