import FFM.Font
import Lean.Data.Json

/-! Compare the executable Lean model with FFM's noninteractive Windows profile installer. -/
open FFM.Font System Lean

private def samples : List (Option String) :=
  none :: ((List.range 38).map toString ++
    ["+008", "0016", "system", "SYSTEM", "-1", "16.5", "65536", "", "+", "++8"]).map some

private def expected : Option String → Option (Option Nat)
  | none => some (resolve none)
  | some text => (parse text).map Preference.size

private def readSize (text : String) : Except String (Option Nat) := do
  let root ← Json.parse text
  let profiles ← root.getObjVal? "profiles"
  let entry ← profiles.getArrVal? 0
  unless (← entry.getObjValAs? String "name") = "FunnyFileManager" do
    throw "unexpected profile name"
  let some font := (← entry.getObj?).find compare "font" | return none
  let some size := (← font.getObj?).find compare "size" | return none
  return some (← size.getNat?)

private def install (exe home : FilePath) : IO UInt32 := do
  let homes := #["HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA", "XDG_CONFIG_HOME"]
  let output ← IO.Process.output {
    cmd := exe.toString
    args := #["--install-terminal-profile"]
    cwd := some home
    env := homes.map fun key => (key, some home.toString)
  }
  return output.exitCode

private def check (exe home : FilePath) (input : Option String) : IO Unit := do
  let profile := home / "Microsoft" / "Windows Terminal" / "Fragments" /
    "FunnyFileManager" / "profile.json"
  if let some value := input then
    IO.FS.writeFile (home / "ffm" / "settings.yaml")
      ("options:\n  FontSize: " ++ (Json.str value).compress ++ "\n")
  let before ← if ← profile.pathExists then IO.FS.readFile profile else pure ""
  let code ← install exe home
  let after ← IO.FS.readFile profile
  match expected input with
  | none =>
    unless code = 1 && before == after do
      throw (IO.userError s!"{repr input} should fail with the original profile intact")
  | some wanted =>
    let actual ← IO.ofExcept (readSize after)
    unless code = 0 && wanted == actual do
      throw (IO.userError s!"{repr input} expected {repr wanted}, got {repr actual} (exit {code})")

def main (args : List String) : IO Unit := do
  let [path] := args | throw (IO.userError "pass the path to the Windows FFM executable")
  let exe ← IO.FS.realPath path
  IO.FS.withTempDir fun home => do
    IO.FS.createDirAll (home / "ffm")
    for input in samples do
      check exe home input
  IO.println s!"FFM and Lean agree on {samples.length} font settings."
