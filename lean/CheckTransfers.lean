import FFM.Transfer
import Lean.Data.Json

/-! Replay the transfer counterexamples on disposable fixtures using FFM's JSON protocol.
    Exit 1 if any user decision is violated. No path is taken from the user's panels. -/
open Lean System FFM.Transfer

private def receive (output : IO.FS.Handle) : IO Json := do
  let frame ← IO.ofExcept (Json.parse (← output.getLine))
  unless frame.getObjValD "ok" == Json.bool true do
    throw (IO.userError s!"FFM protocol error {frame.getObjValD "error"}")
  return (frame.getObjValD "result").getObjValD "state"

private def request (input output : IO.FS.Handle) (message : Json) : IO Json := do
  let mut next := message
  for _ in [:60] do
    input.putStrLn next.compress
    input.flush
    let state ← receive output
    if state.getObjValD "busy" != Json.bool true then return state
    next := Json.mkObj [("operation", "wait"), ("timeout_ms", toJson 100)]
  throw (IO.userError "FFM did not settle")

private def keys (ks : List String) : Json :=
  Json.mkObj [("operation", "input"), ("keys", toJson ks)]

private def ask (send : Json → IO Json) (move : Bool) : IO Unit := do
  let _ ← send (keys ["Home", "Down"])
  let _ ← send (keys [if move then "F6" else "F5"])
  let _ ← send (keys ["Ctrl+A"])
  let _ ← send (Json.mkObj [("operation", "input"), ("text", "target")])
  let state ← send (keys ["Enter"])
  unless (state.getObjValD "modal").getObjValD "kind" == Json.str "existing_file" do
    throw (IO.userError "expected the existing-file dialog")

private def exercise (exe home : FilePath) (move : Bool) (change : Snapshot) : IO Bool := do
  let root := home / "panel"
  let src := root / "a.txt"
  let dst := root / "target"
  IO.FS.createDirAll root
  IO.FS.writeFile src "incoming"
  IO.FS.writeFile dst "original"
  let child ← IO.Process.spawn {
    cmd := exe.toString
    args := #["--automation", "--root", root.toString, "--isolated", "--width", "80",
              "--height", "24"]
    stdin := .piped
    stdout := .piped
    cwd := some root
    env := #["HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA", "XDG_CONFIG_HOME"].map
      fun key => (key, some home.toString)
  }
  let send := request child.stdin child.stdout
  try
    let _ ← receive child.stdout
    ask send move
    if change != .file then IO.FS.rename dst (root / "previous")
    if change == .directoryWithChild || change == .directoryWithoutChild then IO.FS.createDir dst
    if change == .directoryWithChild then IO.FS.writeFile (dst / "a.txt") "different"
    let _ ← send (keys [if change == .directoryWithChild then "O" else "S"])
    let _ ← send (Json.mkObj [("operation", "close")])
    unless (← child.wait) == 0 do throw (IO.userError "FFM did not exit cleanly")
  finally
    if (← child.tryWait).isNone then
      child.kill
      let _ ← child.wait
  unless ← src.pathExists do return false
  unless (← IO.FS.readFile src) == "incoming" do return false
  match change with
  | .file => return (← IO.FS.readFile dst) == "original"
  | .absent => return !(← dst.pathExists)
  | .directoryWithChild => return (← IO.FS.readFile (dst / "a.txt")) == "different"
  | .directoryWithoutChild => return !(← (dst / "a.txt").pathExists)

def main (args : List String) : IO UInt32 := do
  let [path] := args | throw (IO.userError "pass the path to the FFM executable")
  let exe ← IO.FS.realPath path
  let mut failures := 0
  for scenario in [Snapshot.file] ++ violations .skip ++ violations .overwrite do
    let move := scenario != .directoryWithChild
    let passed ← IO.FS.withTempDir fun home => exercise exe home move scenario
    let operation := if move then "F6 Skip" else "F5 Overwrite"
    let result := if passed then "OK" else "FAIL"
    IO.println s!"{result} {operation} {repr scenario}"
    if !passed then failures := failures + 1
  return if failures == 0 then 0 else 1
