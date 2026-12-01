Plan: tests only. The eight failures were fixed row counts in tests/replay_guard.rs.
Earlier commit made counts follow the fixtures; this run adds the owner's independent count from include_str! raw text.
fixture_rows now asserts raw count > 0 and equal to the parsed count; replay counts compare to it.
Next: run cargo test --test replay_guard, then tools/gate.sh.
