# xr-settings

On-demand `0 MB` idle declarative `spatial_applet` settings frontend for openKylin XR 1.0 (Project Lumen).

Decoupled from the resident `xr-settingsd` backend and built strictly on `xr-spatial-kit` + `xr-protocols` (zero own GPU context):
- Aether continuum theme management (`aether.qingkong`, `aether.liuxia`, `aether.xingye`, `aether.lingtou`, `aether.jingtou`, plus persisted DSH live themes)
- Generic OS controls (NetworkManager, BlueZ, PipeWire, battery/power)
- Capability-gated hardware controls (only exposing local optics/passthrough on standalone HMDs, or WiVRn bitrate/codec/latency telemetry on Quest 3/wireless streaming hosts)
- DSH privacy, capability tiering, and visual-snapshot audit ledger

Specification in `../openkylin-xr-1.0-lumen/docs/modular-shell-and-apps.md`.
