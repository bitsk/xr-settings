# xr-settings

The application launcher opens a declarative spatial settings panel. Its
`spatial_applet` connection negotiates layout and input with HyperSpace WM.
Closing the panel exits the process and releases its scene. The user service
`xr-settingsd` in the generic `xr-lumen-session` package owns settings access.

The appearance page shows the renderer's advertised Aether presets and stores
the current theme under `$XDG_DATA_HOME/xr/themes`. The WM validates a saved
theme again before restoring it. Four companion skins and fullscreen
convergence apply to the live WM. Narrow-FOV safety retraction stays active.
The device page probes NetworkManager, BlueZ, PipeWire, power profiles and
session-owned passthrough controls, and displays observed horizontal FOV.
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
