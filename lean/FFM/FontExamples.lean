import FFM.Font

/-! Cases also exercised in the settings dialog and the Windows profile installer. -/
namespace FFM.Font

example : resolve none = some 16 := by decide
example : (parse "system").map Preference.size = some none := by decide
example : (parse "+008").map Preference.size = some (some 8) := by decide
example : (parse "36").map Preference.size = some (some 36) := by decide
example : parse "7" = none ∧ parse "37" = none := by decide
example : parse "16.5" = none ∧ parse "-16" = none ∧ parse "" = none := by decide
example : initialConsole 20 none = 20 := by decide
example : initialConsole 12 none = 16 := by decide
example : initialConsole 21 (parse "16") = 16 := by decide
example : initialConsole 12 (parse "system") = 12 := by decide

example : profileWrite true true none (submit none "system") = some none := by decide
example : profileWrite true true none (submit none "37") = none := by decide
example : profileWrite true false none (submit none "18") = none := by decide
example : profileWrite false true none (submit none "18") = none := by decide
example : profileWrite true true (submit none "16") (submit none "016") =
    some (some 16) := by decide

end FFM.Font
