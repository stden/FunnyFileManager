# FunnyFileManager specifications

These Lean 4 models describe decisions made by FFM. Each theorem states a
property of the model. The Windows check below also compares a set of model
predictions with the Rust binary. The proofs do not cover the compiled Rust
program, filesystem races, or the terminal's response to a font request.

## Check the proofs

Install [Lean with elan](https://lean-lang.org/install/), then run these commands
from the repository root.

```sh
cd lean
lake build
```

The [toolchain file](lean-toolchain) selects Lean 4.19.0. The package uses only
the libraries shipped with Lean. Lake treats warnings as errors, including
unfinished proofs. The [Lean workflow](../.github/workflows/lean.yml) builds the
package when its sources change. Cargo builds remain independent of Lean.

## What the models guarantee

- [Panels](FFM/Panels.lean) proves that the focused panel stays visible through
  any sequence of toggle, select, Tab and swap commands. Fullscreen shows the active
  side. Hiding the active panel and showing it again restores visibility while
  leaving focus on the other side. See [panel operations](../src/ops/panels.rs)
  and [visibility rules](../src/models/panelview.rs).
- [Cursor](FFM/Cursor.lean) proves that selection stays in bounds for a fixed
  listing. Paging clamps without wrapping. Opposite moves cancel when the first
  move fits. See [cursor movement](../src/models/panel/cursor.rs).
- [Clashes](FFM/Clashes.lean) proves that a completed F5/F6 dialog returns one
  decision per conflict in the original order. Remember applies only to the
  remaining conflicts. Ending input early models cancellation.
  See [dialog state](../src/models/overlay/existing_file.rs) and
  [transfer handoff](../src/ops/file/clashes.rs).
- [Placement](FFM/Placement.lean) characterizes exactly when a conflicting name
  leads to replacement or a folder merge. Skip and Keep both never select
  replacement. Only newer allows an unreadable timestamp. Facts such as entry
  identity and folder containment are inputs to the model.
  See [placement](../src/ops/file/placement.rs).
- [Font](FFM/Font.lean) covers validation after whitespace trimming, the
  16-point default, the 8–36 range, `system`, and the Windows Terminal profile
  write decision. The classic console can keep a larger existing size.
  See [preferences](../src/models/settings.rs), [startup](../src/font.rs)
  and [Save setup](../src/ops/menu/settings.rs).

## Compare the font model with FFM on Windows

Run these commands from the repository root with the same Lean installation.

```powershell
cargo build --release --bin ffm
Set-Location lean
lake build
lake env lean --run CheckFont.lean ../target/release/ffm.exe
```

[CheckFont](CheckFont.lean) redirects the child's configuration and profile
directories to a temporary directory. It compares the installer's exit status
and profile size with Lean's prediction for the missing setting, every integer
from 0 through 37, and selected strings. Rejected inputs must leave the previous
profile unchanged. A mismatch fails the command.

When changing a rule, update its model, add a boundary example and exercise the
same case in Rust. Import new model modules in [FFM.lean](FFM.lean).

## Reproduce the counterexamples

The [findings](Findings.md) distinguish observations on the release binary from
predictions based on the Rust source. The models include counterexamples to
intended behavior. Successfully checking those proofs confirms that a modeled
failure is possible.

From this directory, run the transfer checks against a local build.

```powershell
lake env lean --run CheckTransfers.lean ../target/release/ffm.exe
```

The command uses temporary directories and exits with status 1 when an answer
is violated. The default Lake build checks the proofs and compiles this driver.
Running the driver against FFM is a separate step.
