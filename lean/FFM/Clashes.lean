import Std

/-!
# Ordered decisions for F5/F6 name clashes

The source identifiers are opaque. The order and multiplicity of the input
list are significant, even when two identifiers compare equal.

Rust counterparts: `src/models/overlay/existing_file.rs` and
`src/ops/file/clashes.rs`. This model stops at the handoff to the transfer.
-/

namespace FFM.Clashes

inductive Choice where
  | overwrite | skip | keepBoth
  deriving DecidableEq, Repr

inductive Policy where
  | ask | overwrite | skip | onlyNewer
  deriving DecidableEq, Repr

def Choice.policy : Choice → Policy
  | .overwrite => .overwrite
  | .skip => .skip
  | .keepBoth => .ask

variable {α : Type}

/-- Every open dialog has a current source. Only an open dialog accepts input. -/
structure Dialog (α : Type) where
  prior : List (α × Policy)
  current : α
  rest : List α
  deriving DecidableEq, Repr

def start (first : α) (rest : List α) : Dialog α := ⟨[], first, rest⟩

def Dialog.sources (d : Dialog α) : List α :=
  d.prior.map Prod.fst ++ d.current :: d.rest

inductive Outcome (α : Type) where
  | waiting (dialog : Dialog α)
  | ready (decisions : List (α × Policy))
  deriving DecidableEq, Repr

def Outcome.answers : Outcome α → List (α × Policy)
  | .waiting d => d.prior
  | .ready decisions => decisions

def Outcome.pending : Outcome α → List α
  | .waiting d => d.current :: d.rest
  | .ready _ => []

def Outcome.complete : Outcome α → Bool
  | .waiting _ => false
  | .ready _ => true

/-- One call to `ExistingFile::answer`. Remember affects the unanswered suffix only. -/
def answer (d : Dialog α) (choice : Choice) (remember : Bool) : Outcome α :=
  let prior := d.prior ++ [(d.current, choice.policy)]
  match remember, d.rest with
  | true, rest => .ready (prior ++ rest.map fun src => (src, choice.policy))
  | false, [] => .ready prior
  | false, next :: rest => .waiting ⟨prior, next, rest⟩

/-- The previous decisions are unchanged and the new ones cover exactly the chosen prefix. -/
theorem recorded (d : Dialog α) (c : Choice) (r : Bool) :
    (answer d c r).answers =
      d.prior ++ (d.current :: (if r then d.rest else [])).map (fun src => (src, c.policy)) := by
  rcases d with ⟨prior, current, rest⟩
  cases r <;> cases rest <;> simp [answer, Outcome.answers]

theorem source_order (d : Dialog α) (c : Choice) (r : Bool) :
    (answer d c r).answers.map Prod.fst ++ (answer d c r).pending = d.sources := by
  rcases d with ⟨prior, current, rest⟩
  cases r <;> cases rest <;>
    simp [answer, Outcome.answers, Outcome.pending, Dialog.sources, Function.comp_def]

theorem completion (d : Dialog α) (c : Choice) (r : Bool) :
    (answer d c r).complete = true ↔ r = true ∨ d.rest = [] := by
  rcases d with ⟨prior, current, rest⟩
  cases r <;> cases rest <;> simp [answer, Outcome.complete]

/-- No handoff when input ends or the user cancels before the last answer.
Once the dialog closes, further inputs cannot change its decisions. -/
def resolve (d : Dialog α) : List (Choice × Bool) → Option (List (α × Policy))
  | [] => none
  | (c, r) :: inputs =>
    match answer d c r with
    | .waiting next => resolve next inputs
    | .ready decisions => some decisions

/-- A transfer can start exactly when each pending clash has its own answer
or an answer has been marked for all remaining clashes. -/
theorem resolve_complete_iff (d : Dialog α) (inputs : List (Choice × Bool)) :
    (resolve d inputs).isSome = true ↔
      d.rest.length < inputs.length ∨ inputs.any Prod.snd = true := by
  induction inputs generalizing d with
  | nil => simp [resolve]
  | cons input rest ih =>
    rcases input with ⟨c, r⟩
    rcases d with ⟨prior, current, tail⟩
    cases r <;> cases tail <;> simp [resolve, answer, ih]

/-- Every successful sequence gives one policy per original source in input order. -/
theorem resolve_order (d : Dialog α) (inputs : List (Choice × Bool))
    (decisions : List (α × Policy)) (h : resolve d inputs = some decisions) :
    decisions.map Prod.fst = d.sources := by
  induction inputs generalizing d with
  | nil => simp [resolve] at h
  | cons input rest ih =>
    rcases input with ⟨c, r⟩
    have order := source_order d c r
    cases step : answer d c r with
    | waiting next =>
      simp [resolve, step] at h
      rw [ih next h]
      rw [step] at order
      exact order
    | ready result =>
      simp [resolve, step] at h
      rw [step] at order
      simpa [Outcome.answers, Outcome.pending, h] using order

-- Skip the first clash, then remember Overwrite for the remaining two.
example : resolve (start "a" ["b", "c"]) [(.skip, false), (.overwrite, true)] =
    some [("a", .skip), ("b", .overwrite), ("c", .overwrite)] := by
  decide

example : resolve (start "a" ["b"]) [(.overwrite, false)] = none := by decide

-- Keep both becomes Ask, which places a clashing entry beside the original.
example : answer (start "a" []) .keepBoth false = .ready [("a", .ask)] := by
  decide

end FFM.Clashes
