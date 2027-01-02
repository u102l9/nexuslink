# Example: NexusLink from a launcher

`nexuslink-ptrun` is a small command-line program that shows how a Windows
launcher (PowerToys Command Palette or Run, Flow Launcher, Raycast) can talk to
NexusLink's [local API](../../../api.md). It isn't an extension you can install,
and it isn't part of NexusLink's downloads: build it, and have your own plugin
call it, or take from it what you need.

It has two commands. `query` prints a JSON list of things to show, `invoke` does
one of them.

## Try it

1. In NexusLink, open **Settings › Connection** and turn on **Local automation API**.
   NexusLink then writes the port and a random token to
   `%LOCALAPPDATA%\NexusLink\api-token.json`, which the program reads.
2. Build it with [Rust](https://rustup.rs):

   ```powershell
   cargo build --release --manifest-path docs/guide/examples/powertoys/Cargo.toml
   ```

3. Ask for the list, with or without something typed:

   ```powershell
   nexuslink-ptrun query ""
   nexuslink-ptrun query "ring"
   nexuslink-ptrun query "https://example.org"
   ```

   Each item has a `title`, a `subtitle`, and the `action` and `arg` to pass to
   `invoke`. The last ones are recent items from the Timeline: a link opens on
   the phone, a file is sent again, copied text goes to the phone's clipboard.
4. Do one:

   ```powershell
   nexuslink-ptrun invoke ring
   nexuslink-ptrun invoke send-clipboard
   nexuslink-ptrun invoke camera photo
   nexuslink-ptrun invoke camera scan
   nexuslink-ptrun invoke send-url "https://example.org"
   nexuslink-ptrun invoke send-text "Hello from the PC"
   nexuslink-ptrun invoke send-file "C:\Users\Alice\Desktop\notes.pdf"
   ```
