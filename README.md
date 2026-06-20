# Cosmic Blink Applet

A native Rust applet for the COSMIC™ desktop environment that sits in your panel and alerts you to blink every 20 minutes to protect your eyes and reduce eye strain.

## Prerequisites

This applet requires **paplay** (provided by PulseAudio/PipeWire) on your host system to trigger the audio alert upon timer completion.

## How it Works & Technical Details

This project utilizes an Elm-style Model-View-Update (MVU) design pattern natively integrated with `libcosmic` and `iced`.

* **Timer Duration**: Hardcoded to a single, recurring 20-minute countdown cycle.
* **Notification Matrix**: Triggers standard D-Bus desktop notifications reading `"Time to Blink! Protect your eyes."` using the `notify-rust` crate.
* **Audio Alerts**: Spawns a dedicated background thread to play the standard system alert sound (`message-new-instant.oga`) without blocking the main event loop or leaking zombie processes.

> This project is created and maintained by sajiiiid ([@sajiiiid](https://github.com/sajiiiid)). It is not affiliated with or endorsed by System76.

![Screenshot](screenshot.png)

## Installation

A [justfile](./justfile) is included by default for the [casey/just](https://github.com/casey/just) command runner.

* `just` builds the application with the default `just build-release` recipe
* `just run` builds and runs the application
* `just install` installs the project into the system (requires `sudo`)
* `just install-user` installs the project to user-local directory (`~/.local`) without requiring root access
* `just vendor` creates a vendored tarball
* `just build-vendored` compiles with vendored dependencies from that tarball
* `just check` runs clippy on the project to check for linter warnings
* `just check-json` can be used by IDEs that support LSP

### NixOS

NixOS users should use the [Flatpak package](https://github.com/pop-os/cosmic-flatpak/pull/116) for now.

### Flatpak

A [cosmic-flatpak package](https://github.com/pop-os/cosmic-flatpak/pull/116) is in review.

## Translators

[Fluent](https://projectfluent.org/) is used for localization of the software. Fluent's translation files are found in the [i18n directory](./i18n). New translations may copy the [English (en) localization](./i18n/en) of the project, rename `en` to the desired [ISO 639-1 language code](https://en.wikipedia.org/wiki/List_of_ISO_639-1_codes), and then translations can be provided for each [message identifier](https://projectfluent.org/fluent/guide/hello.html). If no translation is necessary, the message may be omitted.

## Packaging

If packaging for a Linux distribution, vendor dependencies locally with the `vendor` rule, and build with the vendored sources using the `build-vendored` rule. When installing files, use the `rootdir` and `prefix` variables to change installation paths.

```sh
just vendor
just build-vendored
just rootdir=debian/cosmic-ext-blink-applet prefix=/usr install
```

It is recommended to build a source tarball with the vendored dependencies, which can typically be done by running `just vendor` on the host system before it enters the build environment.

## Developers

Developers should install [rustup][rustup] and configure their editor to use [rust-analyzer][rust-analyzer].

[fluent]: https://projectfluent.org/
[fluent-guide]: https://projectfluent.org/fluent/guide/hello.html
[iso-codes]: https://en.wikipedia.org/wiki/List_of_ISO_639-1_codes
[just]: https://github.com/casey/just
[rustup]: https://rustup.rs/
[rust-analyzer]: https://rust-analyzer.github.io/

