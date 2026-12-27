# Rustudio SDK copy

This MIT-licensed SDK is copied from the `src-tauri/crates/open-agent-sdk`
submodule at `f18ef82579f42557adef9938cfc0d3215dffeba2`.
The workspace builds this copy so Windows fixes remain reproducible while the
upstream submodule stays pinned.

Rustudio adds its skill directory ahead of the legacy directory, uses the
Rustudio runtime directory name, and removes the empty directory left by
Windows junction deletion. Update these changes when refreshing the SDK.
