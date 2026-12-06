# Analog stick on servers (Horizon native mod)

Horizon rounds a controller's left stick to eight full-speed directions (like WASD) on multiplayer
servers, so an anticheat predicting from key presses doesn't pull the player back. This client-only
native mod restores analog walking on servers: partial tilt walks slower, at the stick's real angle.

Only use it on servers without a movement anticheat (it may cause rubber-banding there).

## How it works

- `controller_move` records the raw stick (after the configured move dead zone) on external servers.
- `movement_input`, which runs after Horizon's eight-direction rounding, writes it back as analog
  axes, pre-scaled so the game's square movement keeps tilt proportional to speed.
- Any `movement_input` listener takes over sprint, so the mod latches sprint while the stick still
  pushes forward and the player isn't sneaking. Keyboard double-tap sprint doesn't work with it.

Pinned to Horizon `8c40222` (Nightly 2026-12-03). It uses only the mod API, so the launcher can
build it for other Horizon versions whose API still matches.

## Install

```sh
horizon-launcher mods add-github https://github.com/itsjaspermilan/horizon-analog-stick --trust-native-code
horizon-launcher native-build --trust-native-code
```

### Bazzite / immutable Linux

The launcher asks for ALSA and libudev development files that Bazzite doesn't ship. A prebuilt-game
mod build only needs them to pass its pre-check, so a user-level pkg-config shim works:

```sh
S=~/.local/share/horizon-devshim; mkdir -p $S/lib $S/pkgconfig
ln -sf /usr/lib64/libasound.so.2 $S/lib/libasound.so
ln -sf /usr/lib64/libudev.so.1 $S/lib/libudev.so
for n in alsa:asound libudev:udev; do pc=${n%%:*}; lib=${n##*:}
  printf 'libdir=%s\n\nName: %s\nDescription: shim\nVersion: 1.2.0\nLibs: -L${libdir} -l%s\nCflags:\n' "$S/lib" "$pc" "$lib" > $S/pkgconfig/$pc.pc
done
PKG_CONFIG_PATH=$S/pkgconfig LIBRARY_PATH=$S/lib horizon-launcher native-build --trust-native-code
```
