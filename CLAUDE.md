- See @README.md for project details
- Don't publish or release without asking me
- Run `cargo fmt`, `cargo clippy --all-targets`, and `cargo test` before committing
- Release process: bump version in Cargo.toml, commit, `cargo publish`, then `git tag -a vX.Y.Z -m "Release vX.Y.Z" && git push origin vX.Y.Z`
- The automated workflow creates the GitHub release with binaries (don't create manually)
- Bump patch version unless told otherwise

## Terminal color compatibility (crossterm)
- Named ANSI colors (Color::DarkCyan, Color::Yellow) - work in Terminal.app, NOT in iTerm2
- RGB colors (Color::Rgb { r, g, b }) - work in iTerm2, NOT in Terminal.app
- 256-color palette (Color::AnsiValue) - works in BOTH - use this for cross-terminal compatibility