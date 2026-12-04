Resolve the retained Wine XLL load failure while preserving the task scope.
Inspect the XLL build, ABI declarations, and harness before changing code.
Run the focused Wine harness and the declared project gate.
Record the result and any limits for the owner and launcher.

2026-12-04: Read the existing XLL implementation. CodeGraph index has no C or shell entries; inspect the named files directly. Focused build extraction failed; use a corrected extraction next.
2026-12-04: Cross build exposed a libgcc_s_seh-1.dll import in the XLL. Link the GCC runtime statically in both binaries. Wine also needs a writable runtime directory in this sandbox.
